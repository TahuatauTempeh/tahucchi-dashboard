use crate::domain::DbSnapshot;
use crate::services::config_service::{AppConfig, EnvLine};
use crate::services::github_service::ReleaseInfo;
use crate::services::mascot_service::MascotFrame;
use eframe::egui;
use std::collections::{HashMap, HashSet};
use std::time::Instant;

// --- MAIN NAVIGATION ROUTES ---
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Route {
    Overview = 0,
    Chats = 1,
    Customize = 2,
    Servers = 3,
    Usage = 4,
    Settings = 5,
}

impl Route {
    pub const ALL: &'static [Route] = &[
        Route::Overview,
        Route::Chats,
        Route::Customize,
        Route::Servers,
        Route::Usage,
    ];

    pub const LABELS: &'static [&'static str] = &[
        "Overview",
        "Chats",
        "Customize",
        "Servers",
        "Usage",
    ];

    pub fn label(self) -> &'static str {
        match self {
            Route::Overview => "Overview",
            Route::Chats => "Chats",
            Route::Customize => "Customize",
            Route::Servers => "Servers",
            Route::Usage => "Usage",
            Route::Settings => "Settings",
        }
    }

    pub fn from_index(idx: usize) -> Self {
        Self::ALL.get(idx).copied().unwrap_or(Route::Overview)
    }

    pub fn from_name(name: &str) -> Self {
        match name.trim() {
            "Chats" | "Chat" | "Terminal" => Route::Chats,
            "Customize" => Route::Customize,
            "Servers" | "History" | "Profiles" => Route::Servers,
            "Usage" => Route::Usage,
            _ => Route::Overview,
        }
    }

    pub fn nav_index(self) -> Option<usize> {
        match self {
            Route::Overview => Some(0),
            Route::Chats => Some(1),
            Route::Customize => Some(2),
            Route::Servers => Some(3),
            Route::Usage => Some(4),
            Route::Settings => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChatUiRole {
    User,
    Assistant,
    System,
}

#[derive(Clone, Debug)]
pub struct ChatUiEntry {
    pub role: ChatUiRole,
    pub content: String,
    pub timestamp: String,
    pub mood: String,
    pub detail: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CustomizeSection {
    Mood,
    Models,
    VoiceAndMc,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ServerSubView {
    History,
    Users,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UsageRange {
    Hours24,
    Days7,
    Days14,
    Days30,
    CustomDays(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateState {
    Idle,
    Checking,
    UpToDate(String),
    UpdateAvailable(ReleaseInfo),
    Failed(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OverviewPopup {
    CloudLogs,
    LocalConsole,
    Grudges,
    Worlds,
}

// --- CENTRAL APP STATE (MVU MODEL) ---
pub struct AppState {
    pub config: AppConfig,
    pub active_route: Route,
    pub snapshot: DbSnapshot,

    // Customize & Settings view state
    pub customize_section: CustomizeSection,
    pub settings_expanded: HashSet<String>,
    pub env_lines: Vec<EnvLine>,
    pub show_secrets: bool,
    pub budget_input: String,
    pub dir_input: String,
    pub new_env_key: String,
    pub new_env_val: String,

    // Usage graph state
    pub usage_range: UsageRange,
    pub usage_custom_days_input: String,

    // Help, Music Drawer, & Companion Mascot state
    pub show_help_modal: bool,
    pub music_drawer_open: bool,
    pub dialog_busy: bool,
    pub logo_texture: Option<egui::TextureHandle>,
    pub mascot_frames: Vec<MascotFrame>,
    pub mascot_textures: Vec<egui::TextureHandle>,
    pub mascot_frame_idx: usize,
    pub mascot_last_frame_at: Instant,
    pub mascot_error: Option<String>,

    // Updater & Bug Report state
    pub update_status: UpdateState,
    pub bug_title: String,
    pub bug_details: String,
    pub bug_include_diag: bool,

    // Unified Servers (History + Users) view state
    pub selected_server_id: Option<String>,
    pub server_sub_view: ServerSubView,
    pub selected_channel: Option<String>,
    pub history_search: String,
    pub selected_user_id: Option<String>,
    pub new_trait_input: String,
    pub traits_expanded: bool,
    pub avatar_textures: HashMap<String, egui::TextureHandle>,
    pub guild_icon_textures: HashMap<String, egui::TextureHandle>,

    // Radial navigation & Chats view state
    pub radial_nav_open: bool,
    pub radial_anim: f32,
    pub bot_avatar_texture: Option<egui::TextureHandle>,
    pub chat_rail_open: bool,
    pub chat_input: String,
    pub chat_busy: bool,
    pub chat_history_nav: Vec<String>,
    pub chat_history_idx: usize,
    pub chat_local_entries: Vec<ChatUiEntry>,
    pub chat_session_tokens: i64,

    // Console, Live2D Hero & Pop-Up Dock state
    pub overview_popup: Option<OverviewPopup>,
    pub live2d_textures: Vec<egui::TextureHandle>,
    pub live2d_frame_delays_ms: Vec<u64>,
    pub live2d_frame_idx: usize,
    pub live2d_last_frame_at: Instant,
    pub live2d_look: [f32; 2],
    pub live2d_poke_amp: f32,
    pub live2d_poke_streak: u8,
    pub live2d_last_poke_at: Option<Instant>,
    pub live2d_annoyed_until: Option<Instant>,
    pub live2d_speech_idx: usize,
    pub live2d_sparks: Vec<[f32; 5]>,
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
            customize_section: CustomizeSection::Mood,
            settings_expanded: HashSet::new(),
            env_lines,
            show_secrets: false,
            budget_input,
            dir_input,
            new_env_key: String::new(),
            new_env_val: String::new(),
            usage_range: UsageRange::Days7,
            usage_custom_days_input: "7".to_string(),
            show_help_modal: false,
            music_drawer_open: false,
            dialog_busy: false,
            logo_texture: None,
            mascot_frames: Vec::new(),
            mascot_textures: Vec::new(),
            mascot_frame_idx: 0,
            mascot_last_frame_at: Instant::now(),
            mascot_error: None,
            update_status: UpdateState::Idle,
            bug_title: String::new(),
            bug_details: String::new(),
            bug_include_diag: true,
            selected_server_id: None,
            server_sub_view: ServerSubView::History,
            selected_channel: None,
            history_search: String::new(),
            selected_user_id: None,
            new_trait_input: String::new(),
            traits_expanded: false,
            avatar_textures: HashMap::new(),
            guild_icon_textures: HashMap::new(),
            auto_scroll_logs: true,
            radial_nav_open: false,
            radial_anim: 0.0,
            bot_avatar_texture: None,
            chat_rail_open: false,
            chat_input: String::new(),
            chat_busy: false,
            chat_history_nav: Vec::new(),
            chat_history_idx: 0,
            chat_local_entries: Vec::new(),
            chat_session_tokens: 0,
            overview_popup: None,
            live2d_textures: Vec::new(),
            live2d_frame_delays_ms: Vec::new(),
            live2d_frame_idx: 0,
            live2d_last_frame_at: Instant::now(),
            live2d_look: [0.0, 0.0],
            live2d_poke_amp: 0.0,
            live2d_poke_streak: 0,
            live2d_last_poke_at: None,
            live2d_annoyed_until: None,
            live2d_speech_idx: 0,
            live2d_sparks: Vec::new(),
            status_banner: None,
            last_refresh: Instant::now(),
        }
    }

    pub fn set_status(&mut self, ok: bool, msg: impl Into<String>) {
        self.status_banner = Some((ok, msg.into(), Instant::now()));
    }
}
