use crate::domain::DbSnapshot;
use crate::services::config_service::{AppConfig, EnvLine};
use eframe::egui;
use std::collections::HashMap;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Route {
    Overview = 0,
    Customize = 1,
    History = 2,
    Profiles = 3,
    Usage = 4,
    Settings = 5,
}

impl Route {
    pub const ALL: &'static [Route] = &[
        Route::Overview,
        Route::Customize,
        Route::History,
        Route::Profiles,
        Route::Usage,
    ];

    pub const LABELS: &'static [&'static str] =
        &["Overview", "Customize", "History", "Profiles", "Usage"];

    pub fn from_index(idx: usize) -> Self {
        Self::ALL.get(idx).copied().unwrap_or(Route::Overview)
    }

    pub fn from_name(name: &str) -> Self {
        match name.trim() {
            "Customize" => Route::Customize,
            "History" => Route::History,
            "Profiles" => Route::Profiles,
            "Usage" => Route::Usage,
            _ => Route::Overview,
        }
    }

    pub fn nav_index(self) -> Option<usize> {
        match self {
            Route::Overview => Some(0),
            Route::Customize => Some(1),
            Route::History => Some(2),
            Route::Profiles => Some(3),
            Route::Usage => Some(4),
            Route::Settings => None,
        }
    }
}

pub struct AppState {
    pub config: AppConfig,
    pub active_route: Route,
    pub snapshot: DbSnapshot,

    // Settings / Customize / Env view state
    pub env_lines: Vec<EnvLine>,
    pub show_secrets: bool,
    pub budget_input: String,
    pub dir_input: String,
    pub new_env_key: String,
    pub new_env_val: String,

    // History view state
    pub selected_channel: Option<String>,
    pub history_search: String,

    // Profiles view state
    pub selected_user_id: Option<String>,
    pub new_trait_input: String,
    pub traits_expanded: bool,
    pub avatar_textures: HashMap<String, egui::TextureHandle>,

    // Console & status feedback
    pub overview_console_mode: bool,
    pub auto_scroll_logs: bool,
    pub status_banner: Option<(bool, String, Instant)>,
    pub last_refresh: Instant,
}

impl AppState {
    pub fn new(config: AppConfig, env_lines: Vec<EnvLine>) -> Self {
        let budget_input = config.daily_token_budget.to_string();
        let dir_input = config.tahucchi_dir.clone();
        let initial_route = Route::from_name(&config.default_tab);
        Self {
            config,
            active_route: initial_route,
            snapshot: DbSnapshot::default(),
            env_lines,
            show_secrets: false,
            budget_input,
            dir_input,
            new_env_key: String::new(),
            new_env_val: String::new(),
            selected_channel: None,
            history_search: String::new(),
            selected_user_id: None,
            new_trait_input: String::new(),
            traits_expanded: false,
            avatar_textures: HashMap::new(),
            auto_scroll_logs: true,
            overview_console_mode: false,
            status_banner: None,
            last_refresh: Instant::now(),
        }
    }

    pub fn set_status(&mut self, ok: bool, msg: impl Into<String>) {
        self.status_banner = Some((ok, msg.into(), Instant::now()));
    }
}
