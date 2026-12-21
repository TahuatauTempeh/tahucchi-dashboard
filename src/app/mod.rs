// --- FILE PURPOSE ---
// Main eframe application shell.
// Owns all background workers/channels, polls their results each frame, renders the UI,
// and forwards emitted AppMessage events to app::update::handle_message.

pub mod message;
pub mod state;
pub mod update;

use crate::services::chat_service::ChatReplyResult;
use crate::services::config_service::{find_env_value, load_env_file, AppConfig};
use crate::services::db_repository::{DbCommand, DbEvent, DbWorker};
use crate::services::github_service::{check_latest_release, ReleaseInfo};
use crate::services::music_service::{play_sfx_bytes, DialogueVoicePlayer, MusicPlayer};
use crate::services::process_service::BotRunner;
use crate::ui;
use crate::ui::effects::UiEffects;
use crate::ui::theme;
use crate::ui::views::overview::LIVE2D_POKE_SFX;
use chrono::Local;
use eframe::egui;
use state::{AppState, ChatUiEntry, ChatUiRole, NotificationAction, NotificationKind, UpdateState};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

// --- ASYNC NATIVE PICKER RESULTS ---
pub enum DialogResult {
    BotFolder(Option<String>),
    MusicFolder(Option<String>),
    MascotFile(Option<String>),
}

// --- MAIN EFRAME APPLICATION ---
pub struct TahucchiDashboardApp {
    state: AppState,
    db: DbWorker,
    runner: BotRunner,
    music: MusicPlayer,
    voice_player: DialogueVoicePlayer,
    effects: UiEffects,
    update_tx: Sender<Result<ReleaseInfo, String>>,
    update_rx: Receiver<Result<ReleaseInfo, String>>,
    dialog_tx: Sender<DialogResult>,
    dialog_rx: Receiver<DialogResult>,
    chat_tx: Sender<Result<(String, ChatReplyResult), (String, String)>>,
    chat_rx: Receiver<Result<(String, ChatReplyResult), (String, String)>>,
}

/* ---------- APP INITIALIZATION ---------- */

impl TahucchiDashboardApp {
    // new(cc) -> Self
    // └── runs once when the app window opens
    // └── loads config + fonts + theme, spawns background db/update threads, and builds initial state
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // load saved preferences from config.json (or defaults if first run)
        let config = AppConfig::load();
        // register monocraft font + cjk fallback before drawing any text
        ui::fonts::install_fonts(&cc.egui_ctx);
        // apply the saved color palette to egui visuals right away
        theme::by_name(&config.theme).apply_visuals(&cc.egui_ctx);

        // read .env from the configured bot folder (empty vec if missing)
        let env_lines = load_env_file(&config.env_path()).unwrap_or_default();
        // pull out the supabase database url if present
        let db_url = find_env_value(&env_lines, "DATABASE_URL");
        // pull out the discord token so we can fetch avatars and server names
        let discord_token = find_env_value(&env_lines, "DISCORD_TOKEN");
        // compute path to the local sqlite fallback database
        let sqlite_path = config.sqlite_path();
        // spawn the background database worker thread so queries never freeze the ui
        let db = DbWorker::spawn(db_url, sqlite_path, discord_token, config.fetch_discord_meta);

        // create channels so background threads can send results back safely
        let (update_tx, update_rx) = mpsc::channel();
        let (dialog_tx, dialog_rx) = mpsc::channel();
        let (chat_tx, chat_rx) = mpsc::channel();
        // clone sender so the startup thread can report the latest github release
        let startup_tx = update_tx.clone();
        thread::spawn(move || {
            let _ = startup_tx.send(check_latest_release());
        });

        // start the background music player with the saved effective volume
        let music = MusicPlayer::new(
            config.effective_music_volume(),
            config.music_dir_override.clone(),
        );
        // build the central mvu state struct
        let mut state = AppState::new(config, env_lines);
        // mark updater as checking until the startup thread responds
        state.update_status = UpdateState::Checking;
        // decode the dancing mascot frames right away
        update::reload_mascot_frames(&mut state);
        // initialize the ui effects engine (sparks, bubbles, pixel cursor)
        let effects = UiEffects::new(state.active_route);

        // hand back the assembled app struct
        Self {
            state,
            db,
            runner: BotRunner::new(),
            music,
            voice_player: DialogueVoicePlayer::new(),
            effects,
            update_tx,
            update_rx,
            dialog_tx,
            dialog_rx,
            chat_tx,
            chat_rx,
        }
    }

    /* ---------- BACKGROUND POLLING ---------- */

    // poll_background(&mut self)
    // └── runs every frame before drawing
    // └── drains messages from db, updater, file pickers, chat api, and handles auto-refresh
    fn poll_background(&mut self) {
        // advance the music player state (loop/next track/position updates)
        self.music.poll();

        // drain every new event from the database background thread
        for evt in self.db.poll_events() {
            match evt {
                DbEvent::Snapshot(snap) => {
                    // drop any local pending chat bubbles that now exist in the db snapshot
                    state::prune_synced_chat_entries(
                        &mut self.state.chat_local_entries,
                        &snap.messages,
                    );
                    // if we're still on the startup loading screen, check if sync succeeded
                    if self.state.startup_sync_pending {
                        if snap.connected && snap.error.is_none() {
                            // unlock the dashboard and trigger the bubbly reveal transition
                            self.state.startup_sync_pending = false;
                            self.state.startup_sync_error = None;
                        } else if let Some(ref err) = snap.error {
                            // save the error so the loading screen can show retry/continue offline
                            self.state.startup_sync_error = Some(err.clone());
                        }
                    }
                    // push a server/db error notification once per distinct error message
                    if let Some(ref err) = snap.error {
                        if self.state.last_db_error_notified.as_deref() != Some(err.as_str()) {
                            let err_msg = err.clone();
                            self.state.last_db_error_notified = Some(err_msg.clone());
                            self.state.push_notification(
                                NotificationKind::Error,
                                "Server / DB Problem",
                                err_msg,
                                NotificationAction::OpenSettingsSection("report".to_string()),
                            );
                        }
                    } else {
                        self.state.last_db_error_notified = None;
                    }
                    // swap in the fresh snapshot
                    self.state.snapshot = snap;
                    // auto-select the first user profile if none is picked yet
                    if self.state.selected_user_id.is_none() {
                        self.state.selected_user_id = self
                            .state
                            .snapshot
                            .profiles
                            .first()
                            .map(|p| p.user_id.clone());
                    }
                    // auto-select the most recent channel if none is picked yet
                    if self.state.selected_channel.is_none() {
                        self.state.selected_channel = self
                            .state
                            .snapshot
                            .messages
                            .last()
                            .map(|m| m.channel_id.clone());
                    }
                }
                DbEvent::ActionStatus { ok, message } => {
                    // show a short status banner at the top when a db action finishes
                    if !ok {
                        self.state.push_notification(
                            NotificationKind::Warning,
                            "Server Notice",
                            message.clone(),
                            NotificationAction::None,
                        );
                    }
                    self.state.set_status(ok, message);
                }
            }
        }

        // check if the github release check finished
        while let Ok(res) = self.update_rx.try_recv() {
            if let Ok(ref info) = res {
                if info.is_newer
                    && self.state.notified_update_tag.as_deref() != Some(info.tag.as_str())
                {
                    self.state.notified_update_tag = Some(info.tag.clone());
                    self.state.push_notification(
                        NotificationKind::Update,
                        format!("Update {} available", info.tag),
                        "Click to open Settings -> About & Updates",
                        NotificationAction::OpenSettingsSection("updates".to_string()),
                    );
                }
            }
            self.state.update_status = match res {
                Ok(info) if info.is_newer => UpdateState::UpdateAvailable(info),
                Ok(info) => UpdateState::UpToDate(info.tag),
                Err(err) => UpdateState::Failed(err),
            };
        }

        // check if any native OS file/folder picker dialog returned a result
        while let Ok(res) = self.dialog_rx.try_recv() {
            // allow opening pickers again
            self.state.dialog_busy = false;
            match res {
                DialogResult::BotFolder(Some(dir)) => {
                    // strip trailing slashes so paths stay tidy
                    let clean = dir.trim_end_matches(&['/', '\\'][..]).to_string();
                    let chosen = if clean.is_empty() { dir } else { clean };
                    // save the new bot folder and reconnect using its .env
                    self.state.dir_input = chosen.clone();
                    self.state.config.tahucchi_dir = chosen;
                    let _ = self.state.config.save();
                    update::reload_env_and_reconnect(&mut self.state, &self.db);
                }
                DialogResult::MusicFolder(Some(dir)) => {
                    // save the custom music folder and rescan tracks right away
                    self.state.config.music_dir_override = dir.clone();
                    let _ = self.state.config.save();
                    self.music.set_custom_dir(dir);
                    self.state.set_status(
                        true,
                        format!(
                            "Music folder updated ({} track(s) found).",
                            self.music.tracks.len()
                        ),
                    );
                }
                DialogResult::MascotFile(Some(path)) => {
                    // save the custom gif/png path and switch away from the 3d cube
                    self.state.config.mascot_path = path;
                    self.state.config.mascot_use_cube = false;
                    let _ = self.state.config.save();
                    update::reload_mascot_frames(&mut self.state);
                }
                // user hit cancel in the dialog, so do nothing
                DialogResult::BotFolder(None)
                | DialogResult::MusicFolder(None)
                | DialogResult::MascotFile(None) => {}
            }
        }

        // check if an ai chat reply came back from the background thread
        while let Ok(res) = self.chat_rx.try_recv() {
            // unlock the chat composer input
            self.state.chat_busy = false;
            let now_hhmm = Local::now().format("%H:%M").to_string();
            match res {
                Ok((user_text, reply)) => {
                    // add up prompt + completion tokens for the session counter
                    let total = reply.prompt_tokens + reply.completion_tokens;
                    self.state.chat_session_tokens += total;
                    let detail = format!("{} tok · {:.1}s", total, reply.elapsed_ms as f64 / 1000.0);
                    // grab current mood (default to warm if empty)
                    let mood = if self.state.snapshot.mood.is_empty() {
                        "warm".to_string()
                    } else {
                        self.state.snapshot.mood.clone()
                    };
                    // show tahucchi's reply immediately before the db round-trip finishes
                    self.state.chat_local_entries.push(ChatUiEntry {
                        role: ChatUiRole::Assistant,
                        content: reply.reply.clone(),
                        timestamp: now_hhmm,
                        created_unix: chrono::Utc::now().timestamp() as f64,
                        mood,
                        detail,
                    });
                    // save both messages + token usage atomically into supabase/sqlite
                    self.db.send(DbCommand::SaveChatTurn {
                        channel_id: "chats".to_string(),
                        user_content: user_text,
                        assistant_content: reply.reply,
                        provider: reply.provider,
                        model: reply.model,
                        prompt_tokens: reply.prompt_tokens,
                        completion_tokens: reply.completion_tokens,
                    });
                    // play the soft poke sfx when she replies (if enabled in settings)
                    if self.state.config.chat_play_sfx {
                        let vol = self.state.config.effective_sound_volume();
                        if vol > 0.001 {
                            play_sfx_bytes("poke", LIVE2D_POKE_SFX, vol);
                        }
                    }
                }
                Err((_user_text, err)) => {
                    // show the api error as a system bubble inside the chat
                    self.state.chat_local_entries.push(ChatUiEntry {
                        role: ChatUiRole::System,
                        content: format!("Reply failed: {err}"),
                        timestamp: now_hhmm,
                        created_unix: chrono::Utc::now().timestamp() as f64,
                        mood: String::new(),
                        detail: String::new(),
                    });
                }
            }
        }

        // auto-hide status banners after 6 seconds so they don't stick around forever
        if let Some((_, _, at)) = &self.state.status_banner {
            if at.elapsed() > Duration::from_secs(6) {
                self.state.status_banner = None;
            }
        }

        // trigger a background db refresh whenever the configured timer elapses
        let interval = self.state.config.refresh_interval_secs;
        if interval > 0 && self.state.last_refresh.elapsed() >= Duration::from_secs(interval) {
            self.state.last_refresh = Instant::now();
            self.db.send(DbCommand::Refresh);
        }
    }
}

/* ---------- EFRAME UPDATE LOOP ---------- */

impl eframe::App for TahucchiDashboardApp {
    // update(&mut self, ctx, _frame)
    // └── called by eframe on every gui frame
    // └── polls background work, schedules repaint rate, draws ui, and handles user clicks
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // first collect any finished background results
        self.poll_background();

        // check if the local bot process is still running
        let is_running = self.runner.is_running();
        // true whenever something smooth is animating on screen
        let has_active_toast = self
            .state
            .notifications
            .iter()
            .any(|n| !n.toast_dismissed && n.toast_shown_at.elapsed() < Duration::from_secs(7));
        let animating = self.state.radial_nav_open
            || (self.state.radial_anim > 0.005 && self.state.radial_anim < 0.995)
            || self.state.chat_busy
            || self.state.startup_sync_pending
            || self.state.startup_sync_fade > 0.01
            || self.effects.is_animating()
            || has_active_toast;
        // pick a fast repaint rate for animations, slower when just idling
        if is_running || animating || self.state.active_route == state::Route::Overview {
            ctx.request_repaint_after(Duration::from_millis(33));
        } else if self.music.playing && !self.music.paused {
            ctx.request_repaint_after(Duration::from_millis(250));
        } else {
            ctx.request_repaint_after(Duration::from_secs(1));
        }

        // render the ui frame and collect any messages emitted by buttons/inputs
        let messages = ui::render(
            ctx,
            &mut self.state,
            &self.runner,
            &self.music,
            &mut self.effects,
            is_running,
        );
        // process every collected message through our mvu update handler
        for msg in messages {
            update::handle_message(
                &mut self.state,
                msg,
                &self.db,
                &mut self.runner,
                &mut self.music,
                &self.voice_player,
                &mut self.effects,
                &self.update_tx,
                &self.dialog_tx,
                &self.chat_tx,
            );
        }
    }
}
