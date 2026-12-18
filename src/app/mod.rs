pub mod message;
pub mod state;
pub mod update;

use crate::services::config_service::{find_env_value, load_env_file, AppConfig};
use crate::services::db_repository::{DbCommand, DbEvent, DbWorker};
use crate::services::github_service::{check_latest_release, ReleaseInfo};
use crate::services::process_service::BotRunner;
use crate::ui;
use crate::ui::theme;
use eframe::egui;
use state::{AppState, UpdateState};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

pub struct TahucchiDashboardApp {
    state: AppState,
    db: DbWorker,
    runner: BotRunner,
    update_tx: Sender<Result<ReleaseInfo, String>>,
    update_rx: Receiver<Result<ReleaseInfo, String>>,
}

impl TahucchiDashboardApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = AppConfig::load();
        ui::fonts::install_fonts(&cc.egui_ctx);
        theme::by_name(&config.theme).apply_visuals(&cc.egui_ctx);

        let env_lines = load_env_file(&config.env_path()).unwrap_or_default();
        let db_url = find_env_value(&env_lines, "DATABASE_URL");
        let discord_token = find_env_value(&env_lines, "DISCORD_TOKEN");
        let sqlite_path = config.sqlite_path();
        let db = DbWorker::spawn(db_url, sqlite_path, discord_token, config.fetch_discord_meta);

        let (update_tx, update_rx) = mpsc::channel();
        let startup_tx = update_tx.clone();
        thread::spawn(move || {
            let _ = startup_tx.send(check_latest_release());
        });

        let mut state = AppState::new(config, env_lines);
        state.update_status = UpdateState::Checking;

        Self {
            state,
            db,
            runner: BotRunner::new(),
            update_tx,
            update_rx,
        }
    }

    fn poll_background(&mut self) {
        for evt in self.db.poll_events() {
            match evt {
                DbEvent::Snapshot(snap) => {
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

        while let Ok(res) = self.update_rx.try_recv() {
            self.state.update_status = match res {
                Ok(info) if info.is_newer => UpdateState::UpdateAvailable(info),
                Ok(info) => UpdateState::UpToDate(info.tag),
                Err(err) => UpdateState::Failed(err),
            };
        }

        if let Some((_, _, at)) = &self.state.status_banner {
            if at.elapsed() > Duration::from_secs(6) {
                self.state.status_banner = None;
            }
        }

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

        let is_running = self.runner.is_running();
        if is_running {
            ctx.request_repaint_after(Duration::from_millis(250));
        } else {
            ctx.request_repaint_after(Duration::from_secs(2));
        }

        let messages = ui::render(ctx, &mut self.state, &self.runner, is_running);
        for msg in messages {
            update::handle_message(
                &mut self.state,
                msg,
                &self.db,
                &mut self.runner,
                &self.update_tx,
            );
        }
    }
}
