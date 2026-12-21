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
use state::{AppState, ChatUiEntry, ChatUiRole, UpdateState};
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

impl TahucchiDashboardApp {
    // Runs once on startup to load config, fonts, theme, DB worker, updater check, and audio players
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = AppConfig::load();
        ui::fonts::install_fonts(&cc.egui_ctx);
        theme::by_name(&config.theme).apply_visuals(&cc.egui_ctx);

        // Read .env from the configured bot folder and start the background DB thread
        let env_lines = load_env_file(&config.env_path()).unwrap_or_default();
        let db_url = find_env_value(&env_lines, "DATABASE_URL");
        let discord_token = find_env_value(&env_lines, "DISCORD_TOKEN");
        let sqlite_path = config.sqlite_path();
        let db = DbWorker::spawn(db_url, sqlite_path, discord_token, config.fetch_discord_meta);

        // Channels let background threads send results back without blocking the GUI thread
        let (update_tx, update_rx) = mpsc::channel();
        let (dialog_tx, dialog_rx) = mpsc::channel();
        let (chat_tx, chat_rx) = mpsc::channel();
        // Kick off a background release check when the app opens
        let startup_tx = update_tx.clone();
        thread::spawn(move || {
            let _ = startup_tx.send(check_latest_release());
        });

        let music = MusicPlayer::new(
            config.effective_music_volume(),
            config.music_dir_override.clone(),
        );
        let mut state = AppState::new(config, env_lines);
        state.update_status = UpdateState::Checking;
        update::reload_mascot_frames(&mut state);
        let effects = UiEffects::new(state.active_route);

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

    // Polls DB snapshots, update check results, music loop, and auto-refresh timers
    fn poll_background(&mut self) {
        self.music.poll();

        // Keep DB snapshots, chat replies, pickers, updater, and music playback flowing
        for evt in self.db.poll_events() {
            match evt {
                DbEvent::Snapshot(snap) => {
                    // Drop any local pending chat bubbles that just came back from Supabase/SQLite
                    state::prune_synced_chat_entries(
                        &mut self.state.chat_local_entries,
                        &snap.messages,
                    );
                    // Unlock the startup loading screen once the first healthy DB snapshot arrives
                    if self.state.startup_sync_pending {
                        if snap.connected && snap.error.is_none() {
                            self.state.startup_sync_pending = false;
                            self.state.startup_sync_error = None;
                        } else if let Some(ref err) = snap.error {
                            self.state.startup_sync_error = Some(err.clone());
                        }
                    }
                    self.state.snapshot = snap;
                    if self.state.selected_user_id.is_none() {
                        self.state.selected_user_id = self
                            .state
                            .snapshot
                            .profiles
                            .first()
                            .map(|p| p.user_id.clone());
                    }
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
                    self.state.set_status(ok, message);
                }
            }
        }

        // Pick up completed GitHub Releases check results
        while let Ok(res) = self.update_rx.try_recv() {
            self.state.update_status = match res {
                Ok(info) if info.is_newer => UpdateState::UpdateAvailable(info),
                Ok(info) => UpdateState::UpToDate(info.tag),
                Err(err) => UpdateState::Failed(err),
            };
        }

        // Pick up results from async native OS file/folder picker dialogs
        while let Ok(res) = self.dialog_rx.try_recv() {
            self.state.dialog_busy = false;
            match res {
                DialogResult::BotFolder(Some(dir)) => {
                    let clean = dir.trim_end_matches(&['/', '\\'][..]).to_string();
                    let chosen = if clean.is_empty() { dir } else { clean };
                    self.state.dir_input = chosen.clone();
                    self.state.config.tahucchi_dir = chosen;
                    let _ = self.state.config.save();
                    update::reload_env_and_reconnect(&mut self.state, &self.db);
                }
                DialogResult::MusicFolder(Some(dir)) => {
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
                    self.state.config.mascot_path = path;
                    self.state.config.mascot_use_cube = false;
                    let _ = self.state.config.save();
                    update::reload_mascot_frames(&mut self.state);
                }
                DialogResult::BotFolder(None)
                | DialogResult::MusicFolder(None)
                | DialogResult::MascotFile(None) => {}
            }
        }

        // Pick up completed AI chat replies from the background HTTP thread
        while let Ok(res) = self.chat_rx.try_recv() {
            self.state.chat_busy = false;
            let now_hhmm = Local::now().format("%H:%M").to_string();
            match res {
                Ok((user_text, reply)) => {
                    let total = reply.prompt_tokens + reply.completion_tokens;
                    self.state.chat_session_tokens += total;
                    let detail = format!("{} tok · {:.1}s", total, reply.elapsed_ms as f64 / 1000.0);
                    let mood = if self.state.snapshot.mood.is_empty() {
                        "warm".to_string()
                    } else {
                        self.state.snapshot.mood.clone()
                    };
                    self.state.chat_local_entries.push(ChatUiEntry {
                        role: ChatUiRole::Assistant,
                        content: reply.reply.clone(),
                        timestamp: now_hhmm,
                        created_unix: chrono::Utc::now().timestamp() as f64,
                        mood,
                        detail,
                    });
                    self.db.send(DbCommand::SaveChatTurn {
                        channel_id: "chats".to_string(),
                        user_content: user_text,
                        assistant_content: reply.reply,
                        provider: reply.provider,
                        model: reply.model,
                        prompt_tokens: reply.prompt_tokens,
                        completion_tokens: reply.completion_tokens,
                    });
                    if self.state.config.chat_play_sfx {
                        let vol = self.state.config.effective_sound_volume();
                        if vol > 0.001 {
                            play_sfx_bytes("poke", LIVE2D_POKE_SFX, vol);
                        }
                    }
                }
                Err((_user_text, err)) => {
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

        // Clear temporary status banners after 6 seconds
        if let Some((_, _, at)) = &self.state.status_banner {
            if at.elapsed() > Duration::from_secs(6) {
                self.state.status_banner = None;
            }
        }

        // Schedule periodic background DB refreshes using the configured interval
        let interval = self.state.config.refresh_interval_secs;
        if interval > 0 && self.state.last_refresh.elapsed() >= Duration::from_secs(interval) {
            self.state.last_refresh = Instant::now();
            self.db.send(DbCommand::Refresh);
        }
    }
}

impl eframe::App for TahucchiDashboardApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_background();

        // Keep smooth 30fps+ animation for the rotating 3D object / dancing GIF on Overview
        let is_running = self.runner.is_running();
        let animating = self.state.radial_nav_open
            || (self.state.radial_anim > 0.005 && self.state.radial_anim < 0.995)
            || self.state.chat_busy
            || self.state.startup_sync_pending
            || self.state.startup_sync_fade > 0.01;
        if is_running || animating || self.state.active_route == state::Route::Overview {
            ctx.request_repaint_after(Duration::from_millis(33));
        } else if self.music.playing && !self.music.paused {
            ctx.request_repaint_after(Duration::from_millis(250));
        } else {
            ctx.request_repaint_after(Duration::from_secs(1));
        }

        // Render the entire UI frame and collect user actions as AppMessages
        let messages = ui::render(
            ctx,
            &mut self.state,
            &self.runner,
            &self.music,
            &mut self.effects,
            is_running,
        );
        // Apply every emitted message in order through the MVU update handler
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
