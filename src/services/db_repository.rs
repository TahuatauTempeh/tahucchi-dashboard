// --- FILE PURPOSE ---
// Database Repository Pattern layer (Supabase PostgreSQL + local SQLite fallback).
// Runs all DB queries, atomic SaveChatTurn writes with reconnect-and-retry,
// and Discord metadata enrichment on a dedicated background worker thread (DbWorker).

use crate::domain::{
    ChatRow, DbSnapshot, DiscordGuild, DiscordUserMeta, McWorld, ModelUsage, UsagePoint,
    UserProfile,
};
use crate::services::discord_api::{
    fetch_bot_guilds, resolve_bot_profile, resolve_channel_info, resolve_user_profile,
    ResolvedChannel,
};
use chrono::Local;
use native_tls::TlsConnector;
use postgres::{Client, NoTls};
use postgres_native_tls::MakeTlsConnector;
use rusqlite::Connection;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

pub trait BotRepository {
    fn backend_label(&self) -> &'static str;
    fn fetch_snapshot(&mut self, today_ts: f64, week_ts: f64) -> Result<DbSnapshot, String>;
    fn set_mood(&mut self, mood: &str, ts: f64) -> Result<(), String>;
    fn forgive_user(&mut self, user_id: &str) -> Result<(), String>;
    fn update_traits(&mut self, user_id: &str, traits: &str) -> Result<(), String>;
    #[allow(clippy::too_many_arguments)]
    fn save_chat_turn(
        &mut self,
        channel_id: &str,
        user_content: &str,
        assistant_content: &str,
        provider: &str,
        model: &str,
        prompt_tokens: i64,
        completion_tokens: i64,
        ts: f64,
    ) -> Result<(), String>;
}

pub struct PostgresRepository {
    client: Client,
}

impl PostgresRepository {
    pub fn connect(raw_url: &str) -> Result<Self, String> {
        let (clean_url, use_tls) = sanitize_pg_url(raw_url);
        let client = if use_tls {
            let tls = TlsConnector::builder()
                .danger_accept_invalid_certs(true)
                .build()
                .map_err(|e| e.to_string())?;
            Client::connect(&clean_url, MakeTlsConnector::new(tls)).map_err(|e| e.to_string())?
        } else {
            Client::connect(&clean_url, NoTls).map_err(|e| e.to_string())?
        };
        Ok(Self { client })
    }
}

impl BotRepository for PostgresRepository {
    fn backend_label(&self) -> &'static str {
        "Supabase (PostgreSQL)"
    }

    fn fetch_snapshot(&mut self, today_ts: f64, week_ts: f64) -> Result<DbSnapshot, String> {
        let mut snap = DbSnapshot {
            connected: true,
            backend_label: self.backend_label().to_string(),
            ..Default::default()
        };

        if let Ok(rows) = self
            .client
            .query("SELECT key, value, updated_at FROM bot_state", &[])
        {
            for r in rows {
                let k: String = r.get(0);
                let v: String = r.get(1);
                let ts: f64 = r.get(2);
                if k == "mood" {
                    snap.mood = v;
                } else if k == "mood_next_shift" {
                    snap.mood_next_shift = v.parse::<f64>().unwrap_or(0.0);
                } else if k == "bot_heartbeat" {
                    snap.bot_host = v;
                    snap.bot_heartbeat_at = ts;
                }
            }
        }

        snap.total_messages_count = self
            .client
            .query_one("SELECT COUNT(*) FROM chat_history", &[])
            .map(|r| r.get::<_, i64>(0))
            .unwrap_or(0);

        let msg_rows = self
            .client
            .query(
                "SELECT id, channel_id, role, content, created_at FROM chat_history ORDER BY id DESC LIMIT 150",
                &[],
            )
            .map_err(|e| e.to_string())?;
        let mut msgs: Vec<ChatRow> = msg_rows
            .into_iter()
            .map(|r| ChatRow {
                id: r.get(0),
                channel_id: r.get(1),
                role: r.get(2),
                content: r.get(3),
                created_at: r.get(4),
            })
            .collect();
        msgs.reverse();
        snap.messages = msgs;

        let prof_rows = self
            .client
            .query(
                "SELECT user_id, username, display_name, traits, is_creator, is_offended, offended_reason, message_count, last_seen \
                 FROM user_profiles ORDER BY is_creator DESC, last_seen DESC",
                &[],
            )
            .map_err(|e| e.to_string())?;
        snap.profiles = prof_rows
            .into_iter()
            .map(|r| UserProfile {
                user_id: r.get(0),
                username: r.get(1),
                display_name: r.get(2),
                traits: r.get(3),
                is_creator: r.get(4),
                is_offended: r.get(5),
                offended_reason: r.get(6),
                message_count: r.get::<_, i32>(7) as i64,
                last_seen: r.get(8),
            })
            .collect();

        if let Ok(world_rows) = self.client.query(
            "SELECT world_id, world_name, host_type, last_seen FROM mc_worlds ORDER BY last_seen DESC LIMIT 10",
            &[],
        ) {
            snap.worlds = world_rows
                .into_iter()
                .map(|r| McWorld {
                    world_id: r.get(0),
                    world_name: r.get(1),
                    host_type: r.get(2),
                    last_seen: r.get(3),
                })
                .collect();
        }

        let usage_sql = "\
            SELECT model, \
                   COUNT(*)::BIGINT, \
                   COALESCE(SUM(prompt_tokens), 0)::BIGINT, \
                   COALESCE(SUM(completion_tokens), 0)::BIGINT, \
                   COALESCE(SUM(total_tokens), 0)::BIGINT, \
                   COALESCE(SUM(CASE WHEN status_code = 429 THEN 1 ELSE 0 END), 0)::BIGINT \
            FROM usage_logs \
            WHERE created_at >= $1 \
            GROUP BY model \
            ORDER BY COALESCE(SUM(total_tokens), 0) DESC";

        if let Ok(rows) = self.client.query(usage_sql, &[&today_ts]) {
            snap.today_usage = rows.into_iter().map(map_pg_usage).collect();
        }
        if let Ok(rows) = self.client.query(usage_sql, &[&week_ts]) {
            snap.week_usage = rows.into_iter().map(map_pg_usage).collect();
        }

        let history_since = today_ts - 89.0 * 86_400.0;
        if let Ok(rows) = self.client.query(
            "SELECT created_at, total_tokens::BIGINT, status_code::BIGINT \
             FROM usage_logs WHERE created_at >= $1 ORDER BY created_at ASC LIMIT 5000",
            &[&history_since],
        ) {
            snap.usage_history = rows
                .into_iter()
                .map(|r| UsagePoint {
                    created_at: r.get(0),
                    total_tokens: r.get(1),
                    status_code: r.get(2),
                })
                .collect();
        }

        Ok(snap)
    }

    fn set_mood(&mut self, mood: &str, ts: f64) -> Result<(), String> {
        self.client
            .execute(
                "INSERT INTO bot_state (key, value, updated_at) VALUES ('mood', $1, $2) \
                 ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = EXCLUDED.updated_at",
                &[&mood, &ts],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    fn forgive_user(&mut self, user_id: &str) -> Result<(), String> {
        self.client
            .execute(
                "UPDATE user_profiles SET is_offended = FALSE, offended_reason = '' WHERE user_id = $1",
                &[&user_id],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    fn update_traits(&mut self, user_id: &str, traits: &str) -> Result<(), String> {
        self.client
            .execute(
                "UPDATE user_profiles SET traits = $1 WHERE user_id = $2",
                &[&traits, &user_id],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    fn save_chat_turn(
        &mut self,
        channel_id: &str,
        user_content: &str,
        assistant_content: &str,
        provider: &str,
        model: &str,
        prompt_tokens: i64,
        completion_tokens: i64,
        ts: f64,
    ) -> Result<(), String> {
        let mut tx = self.client.transaction().map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT INTO chat_history (channel_id, role, content, created_at) VALUES ($1, 'user', $2, $3)",
            &[&channel_id, &user_content, &ts],
        )
        .map_err(|e| e.to_string())?;
        let reply_ts = ts + 0.001;
        tx.execute(
            "INSERT INTO chat_history (channel_id, role, content, created_at) VALUES ($1, 'assistant', $2, $3)",
            &[&channel_id, &assistant_content, &reply_ts],
        )
        .map_err(|e| e.to_string())?;
        let p = prompt_tokens.max(0) as i32;
        let c = completion_tokens.max(0) as i32;
        let t = p.saturating_add(c);
        tx.execute(
            "INSERT INTO usage_logs (provider, model, prompt_tokens, completion_tokens, total_tokens, status_code, created_at) \
             VALUES ($1, $2, $3, $4, $5, 200, $6)",
            &[&provider, &model, &p, &c, &t, &reply_ts],
        )
        .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())
    }
}

pub struct SqliteRepository {
    conn: Connection,
}

impl SqliteRepository {
    pub fn open(path: &PathBuf) -> Result<Self, String> {
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        Ok(Self { conn })
    }

    #[cfg(test)]
    pub fn from_connection(conn: Connection) -> Self {
        Self { conn }
    }
}

impl BotRepository for SqliteRepository {
    fn backend_label(&self) -> &'static str {
        "Local SQLite"
    }

    fn fetch_snapshot(&mut self, today_ts: f64, week_ts: f64) -> Result<DbSnapshot, String> {
        let mut snap = DbSnapshot {
            connected: true,
            backend_label: self.backend_label().to_string(),
            ..Default::default()
        };

        if let Ok(mut stmt) = self.conn.prepare("SELECT key, value, updated_at FROM bot_state") {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, f64>(2)?,
                ))
            }) {
                for r in rows.flatten() {
                    if r.0 == "mood" {
                        snap.mood = r.1;
                    } else if r.0 == "mood_next_shift" {
                        snap.mood_next_shift = r.1.parse::<f64>().unwrap_or(0.0);
                    } else if r.0 == "bot_heartbeat" {
                        snap.bot_host = r.1;
                        snap.bot_heartbeat_at = r.2;
                    }
                }
            }
        }

        snap.total_messages_count = self
            .conn
            .query_row("SELECT COUNT(*) FROM chat_history", [], |r| r.get::<_, i64>(0))
            .unwrap_or(0);

        if let Ok(mut stmt) = self
            .conn
            .prepare("SELECT id, channel_id, role, content, created_at FROM chat_history ORDER BY id DESC LIMIT 150")
        {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok(ChatRow {
                    id: r.get(0)?,
                    channel_id: r.get(1)?,
                    role: r.get(2)?,
                    content: r.get(3)?,
                    created_at: r.get(4)?,
                })
            }) {
                let mut msgs: Vec<ChatRow> = rows.filter_map(Result::ok).collect();
                msgs.reverse();
                snap.messages = msgs;
            }
        }

        if let Ok(mut pstmt) = self.conn.prepare(
            "SELECT user_id, username, display_name, traits, is_creator, is_offended, offended_reason, message_count, last_seen \
             FROM user_profiles ORDER BY is_creator DESC, last_seen DESC",
        ) {
            if let Ok(rows) = pstmt.query_map([], |r| {
                Ok(UserProfile {
                    user_id: r.get(0)?,
                    username: r.get(1)?,
                    display_name: r.get(2)?,
                    traits: r.get(3)?,
                    is_creator: r.get::<_, i64>(4)? != 0,
                    is_offended: r.get::<_, i64>(5)? != 0,
                    offended_reason: r.get(6)?,
                    message_count: r.get(7)?,
                    last_seen: r.get(8)?,
                })
            }) {
                snap.profiles = rows.filter_map(Result::ok).collect();
            }
        }

        let usage_sql = "\
            SELECT model, \
                   COUNT(*), \
                   COALESCE(SUM(prompt_tokens), 0), \
                   COALESCE(SUM(completion_tokens), 0), \
                   COALESCE(SUM(total_tokens), 0), \
                   COALESCE(SUM(CASE WHEN status_code = 429 THEN 1 ELSE 0 END), 0) \
            FROM usage_logs \
            WHERE created_at >= ?1 \
            GROUP BY model \
            ORDER BY COALESCE(SUM(total_tokens), 0) DESC";

        if let Ok(mut ustmt) = self.conn.prepare(usage_sql) {
            if let Ok(rows) = ustmt.query_map([today_ts], map_sqlite_usage) {
                snap.today_usage = rows.filter_map(Result::ok).collect();
            }
            if let Ok(rows) = ustmt.query_map([week_ts], map_sqlite_usage) {
                snap.week_usage = rows.filter_map(Result::ok).collect();
            }
        }

        let history_since = today_ts - 89.0 * 86_400.0;
        if let Ok(mut hstmt) = self.conn.prepare(
            "SELECT created_at, total_tokens, status_code \
             FROM usage_logs WHERE created_at >= ?1 ORDER BY created_at ASC LIMIT 5000",
        ) {
            if let Ok(rows) = hstmt.query_map([history_since], |r| {
                Ok(UsagePoint {
                    created_at: r.get(0)?,
                    total_tokens: r.get(1)?,
                    status_code: r.get(2)?,
                })
            }) {
                snap.usage_history = rows.filter_map(Result::ok).collect();
            }
        }

        Ok(snap)
    }

    fn set_mood(&mut self, mood: &str, ts: f64) -> Result<(), String> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO bot_state (key, value, updated_at) VALUES ('mood', ?1, ?2)",
                rusqlite::params![mood, ts],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    fn forgive_user(&mut self, user_id: &str) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE user_profiles SET is_offended = 0, offended_reason = '' WHERE user_id = ?1",
                rusqlite::params![user_id],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    fn update_traits(&mut self, user_id: &str, traits: &str) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE user_profiles SET traits = ?1 WHERE user_id = ?2",
                rusqlite::params![traits, user_id],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    fn save_chat_turn(
        &mut self,
        channel_id: &str,
        user_content: &str,
        assistant_content: &str,
        provider: &str,
        model: &str,
        prompt_tokens: i64,
        completion_tokens: i64,
        ts: f64,
    ) -> Result<(), String> {
        self.conn
            .execute(
                "INSERT INTO chat_history (channel_id, role, content, created_at) VALUES (?1, 'user', ?2, ?3)",
                rusqlite::params![channel_id, user_content, ts],
            )
            .map_err(|e| e.to_string())?;
        let reply_ts = ts + 0.001;
        self.conn
            .execute(
                "INSERT INTO chat_history (channel_id, role, content, created_at) VALUES (?1, 'assistant', ?2, ?3)",
                rusqlite::params![channel_id, assistant_content, reply_ts],
            )
            .map_err(|e| e.to_string())?;
        let p = prompt_tokens.max(0);
        let c = completion_tokens.max(0);
        let t = p + c;
        self.conn
            .execute(
                "INSERT INTO usage_logs (provider, model, prompt_tokens, completion_tokens, total_tokens, status_code, created_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, 200, ?6)",
                rusqlite::params![provider, model, p, c, t, reply_ts],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

pub enum DbCommand {
    Configure {
        database_url: Option<String>,
        sqlite_path: PathBuf,
        discord_token: Option<String>,
        fetch_discord_meta: bool,
    },
    Refresh,
    SetMood(String),
    ForgiveUser(String),
    UpdateTraits {
        user_id: String,
        traits: String,
    },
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

pub enum DbEvent {
    Snapshot(DbSnapshot),
    ActionStatus { ok: bool, message: String },
}

pub struct DbWorker {
    tx: Sender<DbCommand>,
    rx: Receiver<DbEvent>,
}

impl DbWorker {
    pub fn spawn(
        database_url: Option<String>,
        sqlite_path: PathBuf,
        discord_token: Option<String>,
        fetch_discord_meta: bool,
    ) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<DbCommand>();
        let (evt_tx, evt_rx) = mpsc::channel::<DbEvent>();

        thread::spawn(move || {
            let mut db_url = database_url;
            let mut sq_path = sqlite_path;
            let mut dc_token = discord_token;
            let mut fetch_meta = fetch_discord_meta;
            let mut channel_cache: HashMap<String, Option<ResolvedChannel>> = HashMap::new();
            let mut user_cache: HashMap<String, Option<DiscordUserMeta>> = HashMap::new();
            let mut guild_cache: Option<Vec<DiscordGuild>> = None;
            let mut bot_profile_cache: Option<Option<DiscordUserMeta>> = None;
            let mut repo = connect_repository(&db_url, &sq_path, &evt_tx);
            let mut snap = poll_snapshot(&mut repo, &db_url, &sq_path);
            enrich_discord_metadata(
                &mut snap,
                &dc_token,
                fetch_meta,
                &mut channel_cache,
                &mut user_cache,
                &mut guild_cache,
                &mut bot_profile_cache,
            );
            let _ = evt_tx.send(DbEvent::Snapshot(snap));

            while let Ok(cmd) = cmd_rx.recv() {
                match cmd {
                    DbCommand::Configure {
                        database_url,
                        sqlite_path,
                        discord_token,
                        fetch_discord_meta,
                    } => {
                        if discord_token != dc_token {
                            channel_cache.clear();
                            user_cache.clear();
                            guild_cache = None;
                            bot_profile_cache = None;
                        }
                        db_url = database_url;
                        sq_path = sqlite_path;
                        dc_token = discord_token;
                        fetch_meta = fetch_discord_meta;
                        repo = connect_repository(&db_url, &sq_path, &evt_tx);
                        let mut snap = poll_snapshot(&mut repo, &db_url, &sq_path);
                        enrich_discord_metadata(
                            &mut snap,
                            &dc_token,
                            fetch_meta,
                            &mut channel_cache,
                            &mut user_cache,
                            &mut guild_cache,
                            &mut bot_profile_cache,
                        );
                        let _ = evt_tx.send(DbEvent::Snapshot(snap));
                    }
                    DbCommand::Refresh => {
                        if repo.is_none() {
                            repo = connect_repository(&db_url, &sq_path, &evt_tx);
                        }
                        let mut snap = poll_snapshot(&mut repo, &db_url, &sq_path);
                        enrich_discord_metadata(
                            &mut snap,
                            &dc_token,
                            fetch_meta,
                            &mut channel_cache,
                            &mut user_cache,
                            &mut guild_cache,
                            &mut bot_profile_cache,
                        );
                        let _ = evt_tx.send(DbEvent::Snapshot(snap));
                    }
                    DbCommand::SetMood(mood) => {
                        if repo.is_none() {
                            repo = connect_repository(&db_url, &sq_path, &evt_tx);
                        }
                        let ts = now_epoch();
                        let mut res = match repo.as_mut() {
                            Some(r) => r.set_mood(&mood, ts),
                            None => Err("Not connected to database".to_string()),
                        };
                        if res.is_err() {
                            repo = connect_repository(&db_url, &sq_path, &evt_tx);
                            res = match repo.as_mut() {
                                Some(r) => r.set_mood(&mood, ts),
                                None => Err("Not connected to database".to_string()),
                            };
                        }
                        emit_action(&evt_tx, &mut repo, res, format!("Mood updated to '{mood}'."));
                        let mut snap = poll_snapshot(&mut repo, &db_url, &sq_path);
                        enrich_discord_metadata(
                            &mut snap,
                            &dc_token,
                            fetch_meta,
                            &mut channel_cache,
                            &mut user_cache,
                            &mut guild_cache,
                            &mut bot_profile_cache,
                        );
                        let _ = evt_tx.send(DbEvent::Snapshot(snap));
                    }
                    DbCommand::ForgiveUser(user_id) => {
                        if repo.is_none() {
                            repo = connect_repository(&db_url, &sq_path, &evt_tx);
                        }
                        let mut res = match repo.as_mut() {
                            Some(r) => r.forgive_user(&user_id),
                            None => Err("Not connected to database".to_string()),
                        };
                        if res.is_err() {
                            repo = connect_repository(&db_url, &sq_path, &evt_tx);
                            res = match repo.as_mut() {
                                Some(r) => r.forgive_user(&user_id),
                                None => Err("Not connected to database".to_string()),
                            };
                        }
                        emit_action(&evt_tx, &mut repo, res, "Cleared grudge for user.".to_string());
                        let mut snap = poll_snapshot(&mut repo, &db_url, &sq_path);
                        enrich_discord_metadata(
                            &mut snap,
                            &dc_token,
                            fetch_meta,
                            &mut channel_cache,
                            &mut user_cache,
                            &mut guild_cache,
                            &mut bot_profile_cache,
                        );
                        let _ = evt_tx.send(DbEvent::Snapshot(snap));
                    }
                    DbCommand::UpdateTraits { user_id, traits } => {
                        if repo.is_none() {
                            repo = connect_repository(&db_url, &sq_path, &evt_tx);
                        }
                        let mut res = match repo.as_mut() {
                            Some(r) => r.update_traits(&user_id, &traits),
                            None => Err("Not connected to database".to_string()),
                        };
                        if res.is_err() {
                            repo = connect_repository(&db_url, &sq_path, &evt_tx);
                            res = match repo.as_mut() {
                                Some(r) => r.update_traits(&user_id, &traits),
                                None => Err("Not connected to database".to_string()),
                            };
                        }
                        emit_action(&evt_tx, &mut repo, res, "Saved updated traits.".to_string());
                        let mut snap = poll_snapshot(&mut repo, &db_url, &sq_path);
                        enrich_discord_metadata(
                            &mut snap,
                            &dc_token,
                            fetch_meta,
                            &mut channel_cache,
                            &mut user_cache,
                            &mut guild_cache,
                            &mut bot_profile_cache,
                        );
                        let _ = evt_tx.send(DbEvent::Snapshot(snap));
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
                        if repo.is_none() {
                            repo = connect_repository(&db_url, &sq_path, &evt_tx);
                        }
                        let ts = now_epoch();
                        let mut res = match repo.as_mut() {
                            Some(r) => r.save_chat_turn(
                                &channel_id,
                                &user_content,
                                &assistant_content,
                                &provider,
                                &model,
                                prompt_tokens,
                                completion_tokens,
                                ts,
                            ),
                            None => Err("Not connected to database".to_string()),
                        };
                        if res.is_err() {
                            // One-shot reconnect & retry for idle Supabase pooler disconnects
                            repo = connect_repository(&db_url, &sq_path, &evt_tx);
                            res = match repo.as_mut() {
                                Some(r) => r.save_chat_turn(
                                    &channel_id,
                                    &user_content,
                                    &assistant_content,
                                    &provider,
                                    &model,
                                    prompt_tokens,
                                    completion_tokens,
                                    ts,
                                ),
                                None => Err("Not connected to database".to_string()),
                            };
                        }
                        if let Err(err) = res {
                            let _ = evt_tx.send(DbEvent::ActionStatus {
                                ok: false,
                                message: format!("Supabase save failed: {err}"),
                            });
                            repo = None;
                        }
                        let mut snap = poll_snapshot(&mut repo, &db_url, &sq_path);
                        enrich_discord_metadata(
                            &mut snap,
                            &dc_token,
                            fetch_meta,
                            &mut channel_cache,
                            &mut user_cache,
                            &mut guild_cache,
                            &mut bot_profile_cache,
                        );
                        let _ = evt_tx.send(DbEvent::Snapshot(snap));
                    }
                }
            }
        });

        Self { tx: cmd_tx, rx: evt_rx }
    }

    pub fn send(&self, cmd: DbCommand) {
        let _ = self.tx.send(cmd);
    }

    pub fn poll_events(&self) -> Vec<DbEvent> {
        let mut out = Vec::new();
        while let Ok(evt) = self.rx.try_recv() {
            out.push(evt);
        }
        out
    }
}

fn enrich_discord_metadata(
    snap: &mut DbSnapshot,
    discord_token: &Option<String>,
    fetch_meta: bool,
    channel_cache: &mut HashMap<String, Option<ResolvedChannel>>,
    user_cache: &mut HashMap<String, Option<DiscordUserMeta>>,
    guild_cache: &mut Option<Vec<DiscordGuild>>,
    bot_profile_cache: &mut Option<Option<DiscordUserMeta>>,
) {
    for world in &snap.worlds {
        let key = format!("mc:{}", world.world_id);
        let label = format!("MC: {}", world.world_name);
        snap.channel_names.insert(key, label);
    }

    if !fetch_meta {
        return;
    }

    let Some(token) = discord_token.as_deref().map(str::trim).filter(|t| !t.is_empty()) else {
        return;
    };

    if bot_profile_cache.is_none() {
        *bot_profile_cache = Some(resolve_bot_profile(token));
    }
    if let Some(Some(bot_meta)) = bot_profile_cache {
        snap.bot_profile = Some(bot_meta.clone());
    }

    if guild_cache.is_none() {
        *guild_cache = Some(fetch_bot_guilds(token));
    }
    if let Some(guilds) = guild_cache {
        snap.guilds = guilds.clone();
    }

    let mut seen_channels = Vec::new();
    for msg in &snap.messages {
        let ch = &msg.channel_id;
        if !ch.is_empty() && ch.bytes().all(|b| b.is_ascii_digit()) && !seen_channels.contains(ch)
        {
            seen_channels.push(ch.clone());
        }
    }

    for ch in seen_channels {
        if !channel_cache.contains_key(&ch) {
            let resolved = resolve_channel_info(token, &ch);
            channel_cache.insert(ch.clone(), resolved);
        }
        if let Some(Some(info)) = channel_cache.get(&ch) {
            snap.channel_names.insert(ch.clone(), info.name.clone());
            if let Some(gid) = &info.guild_id {
                snap.channel_guilds.insert(ch, gid.clone());
            }
        }
    }

    for prof in &snap.profiles {
        let uid = &prof.user_id;
        if uid.is_empty() || !uid.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        if !user_cache.contains_key(uid) {
            let resolved = resolve_user_profile(token, uid);
            user_cache.insert(uid.clone(), resolved);
        }
        if let Some(Some(meta)) = user_cache.get(uid) {
            snap.discord_users.insert(uid.clone(), meta.clone());
        }
    }
}

fn emit_action(
    evt_tx: &Sender<DbEvent>,
    repo: &mut Option<Box<dyn BotRepository>>,
    res: Result<(), String>,
    ok_msg: String,
) {
    match res {
        Ok(()) => {
            let _ = evt_tx.send(DbEvent::ActionStatus {
                ok: true,
                message: ok_msg,
            });
        }
        Err(err) => {
            *repo = None;
            let _ = evt_tx.send(DbEvent::ActionStatus {
                ok: false,
                message: err,
            });
        }
    }
}

fn try_connect_repository(
    db_url: &Option<String>,
    sqlite_path: &PathBuf,
) -> Result<Box<dyn BotRepository>, (String, String)> {
    if let Some(raw_url) = db_url.as_ref().filter(|s| !s.trim().is_empty()) {
        return PostgresRepository::connect(raw_url)
            .map(|r| Box::new(r) as Box<dyn BotRepository>)
            .map_err(|err| ("Supabase (Error)".to_string(), err));
    }
    if sqlite_path.exists() {
        return SqliteRepository::open(sqlite_path)
            .map(|r| Box::new(r) as Box<dyn BotRepository>)
            .map_err(|err| ("SQLite (Error)".to_string(), err));
    }
    Err(("No Database Configured".to_string(), String::new()))
}

fn connect_repository(
    db_url: &Option<String>,
    sqlite_path: &PathBuf,
    evt_tx: &Sender<DbEvent>,
) -> Option<Box<dyn BotRepository>> {
    match try_connect_repository(db_url, sqlite_path) {
        Ok(repo) => Some(repo),
        Err((backend_label, err)) => {
            if !err.is_empty() {
                let _ = evt_tx.send(DbEvent::Snapshot(DbSnapshot {
                    connected: false,
                    backend_label,
                    error: Some(err),
                    ..Default::default()
                }));
            }
            None
        }
    }
}

fn poll_snapshot(
    repo: &mut Option<Box<dyn BotRepository>>,
    db_url: &Option<String>,
    sqlite_path: &PathBuf,
) -> DbSnapshot {
    let (today_ts, week_ts) = local_day_bounds();
    let Some(r) = repo.as_mut() else {
        return DbSnapshot {
            backend_label: if db_url.as_ref().is_some_and(|u| !u.trim().is_empty()) {
                "Supabase (Disconnected)".to_string()
            } else if sqlite_path.exists() {
                "SQLite (Disconnected)".to_string()
            } else {
                "No Database Configured".to_string()
            },
            ..Default::default()
        };
    };

    match r.fetch_snapshot(today_ts, week_ts) {
        Ok(snap) => snap,
        Err(first_err) => {
            let label = r.backend_label().to_string();
            *repo = None;
            // Transparently reconnect once when an idle pooler connection drops
            if let Ok(mut fresh) = try_connect_repository(db_url, sqlite_path) {
                if let Ok(snap) = fresh.fetch_snapshot(today_ts, week_ts) {
                    *repo = Some(fresh);
                    return snap;
                }
            }
            DbSnapshot {
                connected: false,
                backend_label: label,
                error: Some(first_err),
                ..Default::default()
            }
        }
    }
}

fn sanitize_pg_url(raw: &str) -> (String, bool) {
    let trimmed = raw.trim();
    if let Some((base, query)) = trimmed.split_once('?') {
        let use_tls = query.contains("sslmode=require")
            || query.contains("sslmode=verify")
            || base.contains("supabase");
        let kept: Vec<&str> = query
            .split('&')
            .filter(|kv| {
                let k = kv.split('=').next().unwrap_or("");
                matches!(k, "sslmode" | "connect_timeout" | "application_name")
            })
            .collect();
        let clean = if kept.is_empty() {
            base.to_string()
        } else {
            format!("{base}?{}", kept.join("&"))
        };
        (clean, use_tls)
    } else {
        (trimmed.to_string(), trimmed.contains("supabase"))
    }
}

pub fn now_epoch() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

fn local_day_bounds() -> (f64, f64) {
    let now_local = Local::now();
    let start_today = now_local
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|dt| dt.and_local_timezone(Local).single())
        .map(|dt| dt.timestamp() as f64)
        .unwrap_or_else(|| now_epoch() - 86_400.0);
    let week_ago = start_today - 6.0 * 86_400.0;
    (start_today, week_ago)
}

fn map_pg_usage(r: postgres::Row) -> ModelUsage {
    ModelUsage {
        model: r.get(0),
        requests: r.get(1),
        prompt_tokens: r.get(2),
        completion_tokens: r.get(3),
        total_tokens: r.get(4),
        rate_limits: r.get(5),
    }
}

fn map_sqlite_usage(r: &rusqlite::Row<'_>) -> rusqlite::Result<ModelUsage> {
    Ok(ModelUsage {
        model: r.get(0)?,
        requests: r.get(1)?,
        prompt_tokens: r.get(2)?,
        completion_tokens: r.get(3)?,
        total_tokens: r.get(4)?,
        rate_limits: r.get(5)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sqlite_repository_reads_and_updates_snapshot() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "
            CREATE TABLE bot_state (key TEXT PRIMARY KEY, value TEXT NOT NULL, updated_at REAL NOT NULL DEFAULT 0);
            CREATE TABLE chat_history (id INTEGER PRIMARY KEY AUTOINCREMENT, channel_id TEXT NOT NULL, role TEXT NOT NULL, content TEXT NOT NULL, created_at REAL NOT NULL DEFAULT 0);
            CREATE TABLE user_profiles (user_id TEXT PRIMARY KEY, username TEXT NOT NULL, display_name TEXT NOT NULL, traits TEXT NOT NULL DEFAULT '', is_creator INTEGER NOT NULL DEFAULT 0, is_offended INTEGER NOT NULL DEFAULT 0, offended_reason TEXT NOT NULL DEFAULT '', message_count INTEGER NOT NULL DEFAULT 0, last_seen REAL NOT NULL DEFAULT 0);
            CREATE TABLE usage_logs (id INTEGER PRIMARY KEY AUTOINCREMENT, provider TEXT NOT NULL, model TEXT NOT NULL, prompt_tokens INTEGER NOT NULL DEFAULT 0, completion_tokens INTEGER NOT NULL DEFAULT 0, total_tokens INTEGER NOT NULL DEFAULT 0, status_code INTEGER NOT NULL DEFAULT 200, created_at REAL NOT NULL DEFAULT 0);

            INSERT INTO bot_state VALUES ('mood', 'chill', 100.0);
            INSERT INTO bot_state VALUES ('bot_heartbeat', 'wispbyte', 999.0);
            INSERT INTO user_profiles VALUES ('1', 'friend', 'Friend', 'likes coffee', 0, 1, 'teased too hard', 5, 200.0);
            INSERT INTO usage_logs (provider, model, prompt_tokens, completion_tokens, total_tokens, status_code, created_at)
            VALUES ('groq', 'openai/gpt-oss-120b', 300, 40, 340, 200, 1000.0);
            ",
        )
        .unwrap();

        let mut repo = SqliteRepository::from_connection(conn);
        let snap = repo.fetch_snapshot(500.0, 500.0).unwrap();
        assert_eq!(snap.mood, "chill");
        assert_eq!(snap.bot_host, "wispbyte");
        assert_eq!(snap.bot_heartbeat_at, 999.0);
        assert_eq!(snap.profiles.len(), 1);
        assert!(snap.profiles[0].is_offended);
        assert_eq!(snap.today_usage[0].total_tokens, 340);

        repo.set_mood("playful", 200.0).unwrap();
        repo.forgive_user("1").unwrap();
        repo.update_traits("1", "likes coffee | chill").unwrap();
        repo.save_chat_turn(
            "chats",
            "hello",
            "hi there",
            "groq",
            "openai/gpt-oss-120b",
            12,
            8,
            1001.0,
        )
        .unwrap();

        let updated = repo.fetch_snapshot(500.0, 500.0).unwrap();
        assert_eq!(updated.mood, "playful");
        assert!(!updated.profiles[0].is_offended);
        assert_eq!(updated.profiles[0].traits, "likes coffee | chill");
        assert_eq!(updated.messages.len(), 2);
        assert_eq!(updated.messages[0].channel_id, "chats");
        assert_eq!(updated.messages[1].content, "hi there");
        assert_eq!(updated.today_usage[0].total_tokens, 360);
    }
}
