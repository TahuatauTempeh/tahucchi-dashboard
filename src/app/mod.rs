// main eframe application shell owning background workers and the mvu loop

pub mod message;
pub mod state;
pub mod update;

use crate::services::audio::{playSfxBytes, DialogueVoicePlayer, LoadingAudioPlayer, MusicPlayer};
use crate::services::chat::ChatReplyResult;
use crate::services::config::{findEnvValue, loadEnvFile, AppConfig};
use crate::services::database::{DbCommand, DbEvent, DbWorker};
use crate::services::github::{checkLatestRelease, ReleaseInfo};
use crate::services::process::BotRunner;
use crate::ui;
use crate::ui::components::loading_screen::{loading_loop_audio, transition_reveal_sfx};
use crate::ui::effects::UiEffects;
use crate::ui::theme;
use crate::ui::views::overview::{live2d_poke_sfx, ui_click_sfx};

// softer relative scale for startup loading screen music (squared by perceptualGain -> ~0.61x BGM)
pub(crate) const loading_music_scale: f32 = 0.78;
use chrono::Local;
use eframe::egui;
use state::{AppState, ChatUiEntry, ChatUiRole, NotificationAction, NotificationKind, UpdateState};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

// async results returned by native os file and folder picker dialogs
pub enum DialogResult {
    BotFolder(Option<String>),
    MusicFolder(Option<String>),
    MascotFile(Option<String>),
}

// root eframe application holding ui state, background workers, and channels
pub struct TahucchiDashboardApp {
    state: AppState,
    db: DbWorker,
    runner: BotRunner,
    music: MusicPlayer,
    voice_player: DialogueVoicePlayer,
    loading_audio: LoadingAudioPlayer,
    effects: UiEffects,
    update_tx: Sender<Result<ReleaseInfo, String>>,
    update_rx: Receiver<Result<ReleaseInfo, String>>,
    dialog_tx: Sender<DialogResult>,
    dialog_rx: Receiver<DialogResult>,
    chat_tx: Sender<Result<(String, ChatReplyResult), (String, String)>>,
    chat_rx: Receiver<Result<(String, ChatReplyResult), (String, String)>>,
}

impl TahucchiDashboardApp {
    // fn new(cc: &eframe::CreationContext<'_>)
    // └── loads config, installs fonts and theme, spawns background threads, and builds state
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // load saved preferences or fall back to defaults on first run
        let config = AppConfig::load();

        // register monocraft and cjk fallback fonts before rendering any text
        ui::fonts::installFonts(&cc.egui_ctx);

        // apply the active theme palette to egui visuals right away
        theme::themeByName(&config.theme).applyVisuals(&cc.egui_ctx);

        // read .env from the configured bot directory
        let env_lines = loadEnvFile(&config.env_path()).unwrap_or_default();
        let database_url = findEnvValue(&env_lines, "DATABASE_URL");
        let discord_token = findEnvValue(&env_lines, "DISCORD_TOKEN");
        let sqlite_path = config.sqlite_path();

        // start the background database worker so queries never freeze the ui
        let db = DbWorker::spawn(
            database_url,
            sqlite_path,
            discord_token,
            config.fetch_discord_meta,
        );

        // create mpsc channels for updates, file pickers, and chat replies
        let (update_tx, update_rx) = mpsc::channel();
        let (dialog_tx, dialog_rx) = mpsc::channel();
        let (chat_tx, chat_rx) = mpsc::channel();

        // check github for newer releases asynchronously on startup
        let startup_tx = update_tx.clone();
        thread::spawn(move || {
            let _ = startup_tx.send(checkLatestRelease());
        });

        // start background music player with saved effective volume and shuffle mode
        let mut music = MusicPlayer::new(
            config.effectiveMusicVolume(),
            config.music_dir_override.clone(),
        );
        music.set_shuffle(config.music_shuffle);

        // initialize central mvu state and decode dancing mascot frames
        let mut state = AppState::new(config, env_lines);
        state.update_status = UpdateState::Checking;
        update::reloadMascotFrames(&mut state);

        // start softer looping loading screen music while waiting for startup cloud sync
        let loading_audio = LoadingAudioPlayer::new();
        if state.startup_sync_pending && state.config.loading_music_enabled {
            loading_audio.start(
                loading_loop_audio,
                state.config.effectiveMusicVolume() * loading_music_scale,
            );
        } else if !state.startup_sync_pending && state.config.music_enabled {
            music.play_current();
        }

        // create ui effects engine seeded with the initial route
        let effects = UiEffects::new(state.active_route);

        Self {
            state,
            db,
            runner: BotRunner::new(),
            music,
            voice_player: DialogueVoicePlayer::new(),
            loading_audio,
            effects,
            update_tx,
            update_rx,
            dialog_tx,
            dialog_rx,
            chat_tx,
            chat_rx,
        }
    }

    // fn pollBackground(&mut self)
    // └── drains events from music, database, updater, dialogs, and chat api each frame
    fn pollBackground(&mut self) {
        // poll music playback position and auto-advance when a track finishes
        self.music.poll();

        // drain all queued events from the database worker thread
        for event in self.db.poll_events() {
            match event {
                DbEvent::Snapshot(snapshot) => {
                    // drop local pending chat bubbles once matching rows arrive from db
                    state::pruneSyncedChatEntries(
                        &mut self.state.chat_local_entries,
                        &snapshot.messages,
                    );

                    // mark startup sync ready once connected cleanly (held open at least 2.8s)
                    if self.state.startup_sync_pending {
                        if snapshot.connected && snapshot.error.is_none() {
                            self.state.startup_sync_ready = true;
                            self.state.startup_sync_error = None;
                        } else if let Some(ref error) = snapshot.error {
                            self.state.startup_sync_error = Some(error.clone());
                        }
                    }

                    // notify once per distinct database error message
                    if let Some(ref error) = snapshot.error {
                        if self.state.last_db_error_notified.as_deref() != Some(error.as_str()) {
                            let error_message = error.clone();
                            self.state.last_db_error_notified = Some(error_message.clone());
                            self.state.push_notification(
                                NotificationKind::Error,
                                "Server / DB Problem",
                                error_message,
                                NotificationAction::OpenSettingsSection("report".to_string()),
                            );
                        }
                    } else {
                        self.state.last_db_error_notified = None;
                    }

                    // swap in the fresh snapshot and seed default selections
                    self.state.snapshot = snapshot;
                    if self.state.selected_user_id.is_none() {
                        self.state.selected_user_id = self
                            .state
                            .snapshot
                            .profiles
                            .first()
                            .map(|profile| profile.user_id.clone());
                    }
                    if self.state.selected_channel.is_none() {
                        self.state.selected_channel = self
                            .state
                            .snapshot
                            .messages
                            .last()
                            .map(|message| message.channel_id.clone());
                    }
                }
                DbEvent::ActionStatus { ok, message } => {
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

        // handle completed github release checks
        while let Ok(result) = self.update_rx.try_recv() {
            if let Ok(ref info) = result {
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

            self.state.update_status = match result {
                Ok(info) if info.is_newer => UpdateState::UpdateAvailable(info),
                Ok(info) => UpdateState::UpToDate(info.tag),
                Err(error) => UpdateState::Failed(error),
            };
        }

        // handle results returned from native os file or folder dialogs
        while let Ok(result) = self.dialog_rx.try_recv() {
            self.state.dialog_busy = false;
            match result {
                DialogResult::BotFolder(Some(dir)) => {
                    let clean = dir.trim_end_matches(&['/', '\\'][..]).to_string();
                    let chosen = if clean.is_empty() { dir } else { clean };
                    self.state.dir_input = chosen.clone();
                    self.state.config.tahucchi_dir = chosen;
                    let _ = self.state.config.save();
                    update::reloadEnvAndReconnect(&mut self.state, &self.db);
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
                    update::reloadMascotFrames(&mut self.state);
                }
                DialogResult::BotFolder(None)
                | DialogResult::MusicFolder(None)
                | DialogResult::MascotFile(None) => {}
            }
        }

        // handle completed direct chat llm replies
        while let Ok(result) = self.chat_rx.try_recv() {
            self.state.chat_busy = false;
            let now_hhmm = Local::now().format("%H:%M").to_string();
            match result {
                Ok((user_text, reply)) => {
                    let total_tokens = reply.prompt_tokens + reply.completion_tokens;
                    self.state.chat_session_tokens += total_tokens;
                    let detail = format!(
                        "{} tok · {:.1}s",
                        total_tokens,
                        reply.elapsed_ms as f64 / 1000.0
                    );
                    let mood = if self.state.snapshot.mood.is_empty() {
                        "warm".to_string()
                    } else {
                        self.state.snapshot.mood.clone()
                    };

                    // append optimistic assistant bubble before db round-trip completes
                    self.state.chat_local_entries.push(ChatUiEntry {
                        role: ChatUiRole::Assistant,
                        content: reply.reply.clone(),
                        timestamp: now_hhmm,
                        created_unix: chrono::Utc::now().timestamp() as f64,
                        mood,
                        detail,
                    });

                    // persist both turns and token usage atomically
                    self.db.send(DbCommand::SaveChatTurn {
                        channel_id: "chats".to_string(),
                        user_content: user_text,
                        assistant_content: reply.reply,
                        provider: reply.provider,
                        model: reply.model,
                        prompt_tokens: reply.prompt_tokens,
                        completion_tokens: reply.completion_tokens,
                    });

                    // play soft poke sound effect on reply when enabled
                    if self.state.config.chat_play_sfx {
                        let volume = self.state.config.effectiveSoundVolume();
                        if volume > 0.001 {
                            playSfxBytes("poke", live2d_poke_sfx, volume);
                        }
                    }
                }
                Err((_user_text, error)) => {
                    self.state.chat_local_entries.push(ChatUiEntry {
                        role: ChatUiRole::System,
                        content: format!("Reply failed: {error}"),
                        timestamp: now_hhmm,
                        created_unix: chrono::Utc::now().timestamp() as f64,
                        mood: String::new(),
                        detail: String::new(),
                    });
                }
            }
        }

        // transition out of loading screen after sync is ready and minimum duration elapsed
        if self.state.startup_sync_pending
            && self.state.startup_sync_ready
            && self.state.startup_sync_started_at.elapsed() >= Duration::from_millis(2800)
        {
            self.state.startup_sync_pending = false;
            self.loading_audio.fade_out_and_stop();
            let sfx_volume = self.state.config.effectiveSoundVolume();
            if sfx_volume > 0.001 {
                playSfxBytes("transition", transition_reveal_sfx, sfx_volume);
            }
            if self.state.config.music_enabled && !self.music.playing {
                self.music.play_current();
            }
        }

        // expire status banner after six seconds
        if let Some((_, _, shown_at)) = &self.state.status_banner {
            if shown_at.elapsed() > Duration::from_secs(6) {
                self.state.status_banner = None;
            }
        }

        // schedule automatic background refreshes based on user interval
        let interval = self.state.config.refresh_interval_secs;
        if interval > 0 && self.state.last_refresh.elapsed() >= Duration::from_secs(interval) {
            self.state.last_refresh = Instant::now();
            self.db.send(DbCommand::Refresh);
        }
    }
}

impl eframe::App for TahucchiDashboardApp {
    // fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame)
    // └── runs every frame to poll background state, choose repaint rate, render ui, and handle messages
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.pollBackground();

        let is_running = self.runner.is_running();
        let has_active_toast = self.state.notifications.iter().any(|item| {
            !item.toast_dismissed && item.toast_shown_at.elapsed() < Duration::from_secs(7)
        });
        let animating = self.state.radial_nav_open
            || (self.state.radial_anim > 0.005 && self.state.radial_anim < 0.995)
            || self.state.chat_busy
            || self.state.startup_sync_pending
            || self.state.startup_sync_fade > 0.01
            || self.effects.is_animating()
            || has_active_toast;

        // use faster repaints when animating or showing live2d overview
        if is_running || animating || self.state.active_route == state::Route::Overview {
            ctx.request_repaint_after(Duration::from_millis(33));
        } else if self.music.playing && !self.music.paused {
            ctx.request_repaint_after(Duration::from_millis(250));
        } else {
            ctx.request_repaint_after(Duration::from_secs(1));
        }

        // play a subtle click sound on every primary mouse press
        if ctx.input(|input| input.pointer.primary_pressed()) {
            let click_volume = self.state.config.effectiveSoundVolume() * 0.45;
            if click_volume > 0.001 {
                playSfxBytes("ui_click", ui_click_sfx, click_volume);
            }
        }

        // render current view tree and dispatch all emitted user actions
        let messages = ui::render(
            ctx,
            &mut self.state,
            &self.runner,
            &self.music,
            &mut self.effects,
            is_running,
        );
        for message in messages {
            update::handleMessage(
                &mut self.state,
                message,
                &self.db,
                &mut self.runner,
                &mut self.music,
                &self.voice_player,
                &self.loading_audio,
                &mut self.effects,
                &self.update_tx,
                &self.dialog_tx,
                &self.chat_tx,
            );
        }
    }
}
