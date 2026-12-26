// background database worker thread and discord metadata enrichment

// imports for repositories, domain models, discord api client, and channels
use super::postgres_repository::PostgresRepository;
use super::repository_trait::BotRepository;
use super::sqlite_repository::SqliteRepository;
use crate::domain::{DbSnapshot, DiscordGuild, DiscordUserMeta};
use crate::services::discord::{
    fetchBotGuilds, resolveBotProfile, resolveChannelInfo, resolveUserProfile, ResolvedChannel,
};
use chrono::Local;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

// commands sent from the ui thread to the background database worker
pub enum DbCommand {
    // switch database url, sqlite fallback path, or discord token
    Configure {
        database_url: Option<String>,
        sqlite_path: PathBuf,
        discord_token: Option<String>,
        fetch_discord_meta: bool,
    },
    // fetch a fresh snapshot without changing configuration
    Refresh,
    // update tahucchi's mood inside bot_state
    SetMood(String),
    // clear an active grudge for one user id
    ForgiveUser(String),
    // overwrite the remembered traits string for one user id
    UpdateTraits {
        user_id: String,
        traits: String,
    },
    // save a user message, assistant reply, and token usage row together
    SaveChatTurn {
        channel_id: String,
        user_content: String,
        assistant_content: String,
        provider: String,
        model: String,
        prompt_tokens: i64,
        completion_tokens: i64,
    },
}

// events sent back from the database worker to the ui thread
pub enum DbEvent {
    // fresh database snapshot enriched with discord metadata
    Snapshot(DbSnapshot),
    // short result notice after a write action
    ActionStatus { ok: bool, message: String },
}

// owns channel handles connected to the background database thread
pub struct DbWorker {
    // sender used to enqueue commands
    command_sender: Sender<DbCommand>,
    // receiver drained once per gui frame
    event_receiver: Receiver<DbEvent>,
}

impl DbWorker {
    // fn spawn(database_url, sqlite_path, discord_token, fetch_discord_meta) -> Self
    // └── launches the dedicated db thread and performs an immediate initial snapshot poll
    pub fn spawn(
        database_url: Option<String>,
        sqlite_path: PathBuf,
        discord_token: Option<String>,
        fetch_discord_meta: bool,
    ) -> Self {
        let (command_sender, command_receiver) = mpsc::channel::<DbCommand>();
        let (event_sender, event_receiver) = mpsc::channel::<DbEvent>();

        thread::spawn(move || {
            let mut active_db_url = database_url;
            let mut active_sqlite_path = sqlite_path;
            let mut active_discord_token = discord_token;
            let mut active_fetch_meta = fetch_discord_meta;

            // in-memory caches avoid hammering discord rest api on every refresh tick
            let mut channel_cache: HashMap<String, Option<ResolvedChannel>> = HashMap::new();
            let mut user_cache: HashMap<String, Option<DiscordUserMeta>> = HashMap::new();
            let mut guild_cache: Option<Vec<DiscordGuild>> = None;
            let mut bot_profile_cache: Option<Option<DiscordUserMeta>> = None;

            // connect and push the very first snapshot immediately
            let mut repository =
                connectRepository(&active_db_url, &active_sqlite_path, &event_sender);
            let mut snapshot = pollSnapshot(&mut repository, &active_db_url, &active_sqlite_path);
            enrichDiscordMetadata(
                &mut snapshot,
                &active_discord_token,
                active_fetch_meta,
                &mut channel_cache,
                &mut user_cache,
                &mut guild_cache,
                &mut bot_profile_cache,
            );
            let _ = event_sender.send(DbEvent::Snapshot(snapshot));

            // process queued commands forever until the ui closes and drops the sender
            while let Ok(command) = command_receiver.recv() {
                match command {
                    DbCommand::Configure {
                        database_url,
                        sqlite_path,
                        discord_token,
                        fetch_discord_meta,
                    } => {
                        // clear cached discord profiles whenever the bot token changes
                        if discord_token != active_discord_token {
                            channel_cache.clear();
                            user_cache.clear();
                            guild_cache = None;
                            bot_profile_cache = None;
                        }
                        active_db_url = database_url;
                        active_sqlite_path = sqlite_path;
                        active_discord_token = discord_token;
                        active_fetch_meta = fetch_discord_meta;
                        repository =
                            connectRepository(&active_db_url, &active_sqlite_path, &event_sender);
                    }
                    DbCommand::Refresh => {
                        if repository.is_none() {
                            repository = connectRepository(
                                &active_db_url,
                                &active_sqlite_path,
                                &event_sender,
                            );
                        }
                    }
                    DbCommand::SetMood(mood_name) => {
                        let timestamp = nowEpoch();
                        let write_result = executeWithRetry(
                            &mut repository,
                            &active_db_url,
                            &active_sqlite_path,
                            &event_sender,
                            |repo| repo.setMood(&mood_name, timestamp),
                        );
                        emitActionStatus(
                            &event_sender,
                            &mut repository,
                            write_result,
                            format!("Mood updated to '{mood_name}'."),
                        );
                    }
                    DbCommand::ForgiveUser(user_id) => {
                        let write_result = executeWithRetry(
                            &mut repository,
                            &active_db_url,
                            &active_sqlite_path,
                            &event_sender,
                            |repo| repo.forgiveUser(&user_id),
                        );
                        emitActionStatus(
                            &event_sender,
                            &mut repository,
                            write_result,
                            "Cleared grudge for user.".to_string(),
                        );
                    }
                    DbCommand::UpdateTraits { user_id, traits } => {
                        let write_result = executeWithRetry(
                            &mut repository,
                            &active_db_url,
                            &active_sqlite_path,
                            &event_sender,
                            |repo| repo.updateTraits(&user_id, &traits),
                        );
                        emitActionStatus(
                            &event_sender,
                            &mut repository,
                            write_result,
                            "Saved updated traits.".to_string(),
                        );
                    }
                    DbCommand::SaveChatTurn {
                        channel_id,
                        user_content,
                        assistant_content,
                        provider,
                        model,
                        prompt_tokens,
                        completion_tokens,
                    } => {
                        let timestamp = nowEpoch();
                        let write_result = executeWithRetry(
                            &mut repository,
                            &active_db_url,
                            &active_sqlite_path,
                            &event_sender,
                            |repo| {
                                repo.saveChatTurn(
                                    &channel_id,
                                    &user_content,
                                    &assistant_content,
                                    &provider,
                                    &model,
                                    prompt_tokens,
                                    completion_tokens,
                                    timestamp,
                                )
                            },
                        );
                        if let Err(error) = write_result {
                            let _ = event_sender.send(DbEvent::ActionStatus {
                                ok: false,
                                message: format!("Supabase save failed: {error}"),
                            });
                            repository = None;
                        }
                    }
                }

                // always follow every command with a fresh enriched snapshot
                let mut fresh_snapshot =
                    pollSnapshot(&mut repository, &active_db_url, &active_sqlite_path);
                enrichDiscordMetadata(
                    &mut fresh_snapshot,
                    &active_discord_token,
                    active_fetch_meta,
                    &mut channel_cache,
                    &mut user_cache,
                    &mut guild_cache,
                    &mut bot_profile_cache,
                );
                let _ = event_sender.send(DbEvent::Snapshot(fresh_snapshot));
            }
        });

        Self {
            command_sender,
            event_receiver,
        }
    }

    // fn send(&self, command: DbCommand)
    // └── enqueues a command for the background worker thread
    pub fn send(&self, command: DbCommand) {
        let _ = self.command_sender.send(command);
    }

    // fn pollEvents(&self) -> Vec<DbEvent>
    // └── drains all pending events without blocking the ui thread
    pub fn pollEvents(&self) -> Vec<DbEvent> {
        let mut events = Vec::new();
        while let Ok(event) = self.event_receiver.try_recv() {
            events.push(event);
        }
        events
    }

    // fn poll_events(&self) -> Vec<DbEvent>
    // └── compatibility wrapper during incremental refactor
    pub fn poll_events(&self) -> Vec<DbEvent> {
        self.pollEvents()
    }
}

// retry and connection helpers

// fn executeWithRetry(...) -> Result<(), String>
// └── runs a write closure, reconnecting once and retrying if an idle pooler connection dropped
fn executeWithRetry<F>(
    repository: &mut Option<Box<dyn BotRepository>>,
    database_url: &Option<String>,
    sqlite_path: &PathBuf,
    event_sender: &Sender<DbEvent>,
    mut operation: F,
) -> Result<(), String>
where
    F: FnMut(&mut dyn BotRepository) -> Result<(), String>,
{
    if repository.is_none() {
        *repository = connectRepository(database_url, sqlite_path, event_sender);
    }

    let first_attempt = match repository.as_mut() {
        Some(repo) => operation(repo.as_mut()),
        None => Err("Not connected to database".to_string()),
    };

    if first_attempt.is_ok() {
        return first_attempt;
    }

    // transparent one-shot reconnect & retry for dropped supabase pooler sockets
    *repository = connectRepository(database_url, sqlite_path, event_sender);
    match repository.as_mut() {
        Some(repo) => operation(repo.as_mut()),
        None => Err("Not connected to database".to_string()),
    }
}

// fn enrichDiscordMetadata(...)
// └── populates friendly channel names, guild icons, user avatars, and the bot @me avatar
fn enrichDiscordMetadata(
    snapshot: &mut DbSnapshot,
    discord_token: &Option<String>,
    fetch_metadata: bool,
    channel_cache: &mut HashMap<String, Option<ResolvedChannel>>,
    user_cache: &mut HashMap<String, Option<DiscordUserMeta>>,
    guild_cache: &mut Option<Vec<DiscordGuild>>,
    bot_profile_cache: &mut Option<Option<DiscordUserMeta>>,
) {
    // always map minecraft world ids to readable names even without discord api
    for world in &snapshot.worlds {
        let key = format!("mc:{}", world.world_id);
        let label = format!("MC: {}", world.world_name);
        snapshot.channel_names.insert(key, label);
    }

    if !fetch_metadata {
        return;
    }

    let Some(token) = discord_token
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
    else {
        return;
    };

    // fetch and cache the bot's own discord profile and avatar
    if bot_profile_cache.is_none() {
        *bot_profile_cache = Some(resolveBotProfile(token));
    }
    if let Some(Some(bot_meta)) = bot_profile_cache {
        snapshot.bot_profile = Some(bot_meta.clone());
    }

    // fetch and cache the list of discord servers the bot is in
    if guild_cache.is_none() {
        *guild_cache = Some(fetchBotGuilds(token));
    }
    if let Some(guilds) = guild_cache {
        snapshot.guilds = guilds.clone();
    }

    // collect unique numeric discord channel ids present in the snapshot
    let mut seen_channels = Vec::new();
    for message in &snapshot.messages {
        let channel_id = &message.channel_id;
        if !channel_id.is_empty()
            && channel_id.bytes().all(|byte| byte.is_ascii_digit())
            && !seen_channels.contains(channel_id)
        {
            seen_channels.push(channel_id.clone());
        }
    }

    // resolve and cache each channel name and parent guild id
    for channel_id in seen_channels {
        if !channel_cache.contains_key(&channel_id) {
            let resolved = resolveChannelInfo(token, &channel_id);
            channel_cache.insert(channel_id.clone(), resolved);
        }
        if let Some(Some(info)) = channel_cache.get(&channel_id) {
            snapshot
                .channel_names
                .insert(channel_id.clone(), info.name.clone());
            if let Some(guild_id) = &info.guild_id {
                snapshot.channel_guilds.insert(channel_id, guild_id.clone());
            }
        }
    }

    // resolve and cache each numeric discord user profile and avatar
    for profile in &snapshot.profiles {
        let user_id = &profile.user_id;
        if user_id.is_empty() || !user_id.bytes().all(|byte| byte.is_ascii_digit()) {
            continue;
        }
        if !user_cache.contains_key(user_id) {
            let resolved = resolveUserProfile(token, user_id);
            user_cache.insert(user_id.clone(), resolved);
        }
        if let Some(Some(meta)) = user_cache.get(user_id) {
            snapshot.discord_users.insert(user_id.clone(), meta.clone());
        }
    }
}

// fn emitActionStatus(event_sender, repository, result, success_message)
// └── sends success or failure notice to the ui and drops broken connections
fn emitActionStatus(
    event_sender: &Sender<DbEvent>,
    repository: &mut Option<Box<dyn BotRepository>>,
    result: Result<(), String>,
    success_message: String,
) {
    match result {
        Ok(()) => {
            let _ = event_sender.send(DbEvent::ActionStatus {
                ok: true,
                message: success_message,
            });
        }
        Err(error) => {
            *repository = None;
            let _ = event_sender.send(DbEvent::ActionStatus {
                ok: false,
                message: error,
            });
        }
    }
}

// fn tryConnectRepository(database_url, sqlite_path) -> Result<Box<dyn BotRepository>, (String, String)>
// └── connects to postgres when DATABASE_URL is set, otherwise opens local sqlite if it exists
fn tryConnectRepository(
    database_url: &Option<String>,
    sqlite_path: &PathBuf,
) -> Result<Box<dyn BotRepository>, (String, String)> {
    if let Some(raw_url) = database_url.as_ref().filter(|text| !text.trim().is_empty()) {
        return PostgresRepository::connect(raw_url)
            .map(|repo| Box::new(repo) as Box<dyn BotRepository>)
            .map_err(|error| ("Supabase (Error)".to_string(), error));
    }

    if sqlite_path.exists() {
        return SqliteRepository::open(sqlite_path)
            .map(|repo| Box::new(repo) as Box<dyn BotRepository>)
            .map_err(|error| ("SQLite (Error)".to_string(), error));
    }

    Err(("No Database Configured".to_string(), String::new()))
}

// fn connectRepository(database_url, sqlite_path, event_sender) -> Option<Box<dyn BotRepository>>
// └── wraps tryConnectRepository and emits an error snapshot when connection fails
fn connectRepository(
    database_url: &Option<String>,
    sqlite_path: &PathBuf,
    event_sender: &Sender<DbEvent>,
) -> Option<Box<dyn BotRepository>> {
    match tryConnectRepository(database_url, sqlite_path) {
        Ok(repo) => Some(repo),
        Err((backend_label, error)) => {
            if !error.is_empty() {
                let _ = event_sender.send(DbEvent::Snapshot(DbSnapshot {
                    connected: false,
                    backend_label,
                    error: Some(error),
                    ..Default::default()
                }));
            }
            None
        }
    }
}

// fn pollSnapshot(repository, database_url, sqlite_path) -> DbSnapshot
// └── fetches the latest snapshot and transparently reconnects once on dropped connections
fn pollSnapshot(
    repository: &mut Option<Box<dyn BotRepository>>,
    database_url: &Option<String>,
    sqlite_path: &PathBuf,
) -> DbSnapshot {
    let (today_timestamp, week_timestamp) = localDayBounds();

    let Some(repo) = repository.as_mut() else {
        return DbSnapshot {
            backend_label: if database_url
                .as_ref()
                .is_some_and(|url| !url.trim().is_empty())
            {
                "Supabase (Disconnected)".to_string()
            } else if sqlite_path.exists() {
                "SQLite (Disconnected)".to_string()
            } else {
                "No Database Configured".to_string()
            },
            ..Default::default()
        };
    };

    match repo.fetchSnapshot(today_timestamp, week_timestamp) {
        Ok(snapshot) => snapshot,
        Err(first_error) => {
            let label = repo.backendLabel().to_string();
            *repository = None;

            // retry once with a brand new connection for idle pooler drops
            if let Ok(mut fresh_repo) = tryConnectRepository(database_url, sqlite_path) {
                if let Ok(snapshot) = fresh_repo.fetchSnapshot(today_timestamp, week_timestamp) {
                    *repository = Some(fresh_repo);
                    return snapshot;
                }
            }

            DbSnapshot {
                connected: false,
                backend_label: label,
                error: Some(first_error),
                ..Default::default()
            }
        }
    }
}

// time helpers

// fn nowEpoch() -> f64
// └── returns the current unix timestamp in seconds
pub fn nowEpoch() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs_f64())
        .unwrap_or(0.0)
}

// fn localDayBounds() -> (f64, f64)
// └── computes local midnight today and midnight 6 days ago as unix seconds
fn localDayBounds() -> (f64, f64) {
    let now_local = Local::now();
    let start_today = now_local
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|datetime| datetime.and_local_timezone(Local).single())
        .map(|datetime| datetime.timestamp() as f64)
        .unwrap_or_else(|| nowEpoch() - 86_400.0);
    let week_ago = start_today - 6.0 * 86_400.0;
    (start_today, week_ago)
}

// temporary compatibility alias while callers migrate
pub use nowEpoch as now_epoch;
