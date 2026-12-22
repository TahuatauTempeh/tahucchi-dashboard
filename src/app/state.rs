// --- FILE PURPOSE ---
// Central MVU state (AppState) and navigation enums for the entire dashboard.
// Holds cached DB snapshots, UI toggles, animation timers, texture handles, and chat entries.

use crate::domain::{ChatRow, DbSnapshot};
use crate::services::config_service::{find_env_value, AppConfig, EnvLine};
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

    // Returns the short display name used in headers and tooltips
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

    // Converts a radial nav index (0..5) back into a Route enum
    pub fn from_index(idx: usize) -> Self {
        Self::ALL.get(idx).copied().unwrap_or(Route::Overview)
    }

    // Parses a saved default tab name from config.json (accepts older aliases too)
    pub fn from_name(name: &str) -> Self {
        match name.trim() {
            "Chats" | "Chat" | "Terminal" => Route::Chats,
            "Customize" => Route::Customize,
            "Servers" | "History" | "Profiles" => Route::Servers,
            "Usage" => Route::Usage,
            _ => Route::Overview,
        }
    }

    // Maps a main route to its radial menu slot (Settings returns None)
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

// Sender role for a single bubble rendered in the Chats tab
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChatUiRole {
    User,
    Assistant,
    System,
}

// Local session chat message (kept until the matching DB row arrives from Supabase/SQLite)
#[derive(Clone, Debug)]
pub struct ChatUiEntry {
    pub role: ChatUiRole,
    pub content: String,
    pub timestamp: String,
    pub created_unix: f64,
    pub mood: String,
    pub detail: String,
}

/// Removes local pending chat entries once the matching persisted `#chats` / `#terminal`
/// row comes back from Supabase/SQLite, preventing duplicate messages after a refresh.
pub fn prune_synced_chat_entries(local: &mut Vec<ChatUiEntry>, persisted: &[ChatRow]) {
    local.retain(|entry| {
        let want_role = match entry.role {
            ChatUiRole::System => return true,
            ChatUiRole::User => "user",
            ChatUiRole::Assistant => "assistant",
        };
        let content_trimmed = entry.content.trim();
        !persisted.iter().any(|row| {
            (row.channel_id == "chats" || row.channel_id == "terminal")
                && row.role == want_role
                && row.content.trim() == content_trimmed
                && (row.created_at - entry.created_unix).abs() < 180.0
        })
    });
}

// Sub-sections inside the Customize tab sidebar
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CustomizeSection {
    Mood,
    Models,
    VoiceAndMc,
}

// Toggle between History and Users inside a selected Discord server
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ServerSubView {
    History,
    Users,
}

// Time window presets for the token usage bar graph
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UsageRange {
    Hours24,
    Days7,
    Days14,
    Days30,
    CustomDays(u32),
}

// Live status of the GitHub Releases update checker
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateState {
    Idle,
    Checking,
    UpToDate(String),
    UpdateAvailable(ReleaseInfo),
    Failed(String),
}

// Which bottom dock popup is currently open on the Overview page
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OverviewPopup {
    CloudLogs,
    LocalConsole,
    Grudges,
    Worlds,
}

/* ---------- NOTIFICATION CENTER TYPES ---------- */

// severity/type tag for each notification shown in the bell popup & top toast
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NotificationKind {
    Info,
    Warning,
    Error,
    Update,
}

// optional action fired when the user clicks a notification row or toast
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NotificationAction {
    None,
    OpenSettingsSection(String),
}

// one saved notification entry (also drives its swipeable top toast until dismissed)
#[derive(Clone, Debug)]
pub struct NotificationItem {
    pub id: u64,
    pub kind: NotificationKind,
    pub title: String,
    pub body: String,
    pub timestamp: String,
    pub read: bool,
    pub action: NotificationAction,
    pub toast_shown_at: Instant,
    pub toast_dismissed: bool,
    pub toast_drag_x: f32,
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

    // Startup Wispbyte sync gate state
    pub startup_sync_pending: bool,
    pub startup_sync_started_at: Instant,
    pub startup_sync_error: Option<String>,
    pub startup_sync_fade: f32,
    pub sync_fallback_avatar: Option<egui::TextureHandle>,

    // Notification Center & swipeable top toast state
    pub notifications: Vec<NotificationItem>,
    pub next_notification_id: u64,
    pub show_notifications_popup: bool,
    pub notified_update_tag: Option<String>,
    pub last_db_error_notified: Option<String>,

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
    // Builds initial app state from saved config and parsed .env lines
    pub fn new(config: AppConfig, env_lines: Vec<EnvLine>) -> Self {
        let budget_input = config.daily_token_budget.to_string();
        let dir_input = config.tahucchi_dir.clone();
        let initial_route = Route::from_name(&config.default_tab);
        let startup_sync_pending = find_env_value(&env_lines, "DATABASE_URL").is_some();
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
            startup_sync_pending,
            startup_sync_started_at: Instant::now(),
            startup_sync_error: None,
            startup_sync_fade: if startup_sync_pending { 1.0 } else { 0.0 },
            sync_fallback_avatar: None,
            notifications: Vec::new(),
            next_notification_id: 1,
            show_notifications_popup: false,
            notified_update_tag: None,
            last_db_error_notified: None,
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

    // Shows a temporary green/red banner message in the sub-header strip
    pub fn set_status(&mut self, ok: bool, msg: impl Into<String>) {
        self.status_banner = Some((ok, msg.into(), Instant::now()));
    }

    // push_notification(&mut self, kind, title, body, action)
    // └── adds a new notification at the front of the list (capped at 40 entries)
    // └── also triggers its top swipeable toast immediately
    pub fn push_notification(
        &mut self,
        kind: NotificationKind,
        title: impl Into<String>,
        body: impl Into<String>,
        action: NotificationAction,
    ) {
        let id = self.next_notification_id;
        self.next_notification_id = self.next_notification_id.wrapping_add(1).max(1);
        let timestamp = chrono::Local::now().format("%H:%M").to_string();
        self.notifications.insert(
            0,
            NotificationItem {
                id,
                kind,
                title: title.into(),
                body: body.into(),
                timestamp,
                read: false,
                action,
                toast_shown_at: Instant::now(),
                toast_dismissed: false,
                toast_drag_x: 0.0,
            },
        );
        if self.notifications.len() > 40 {
            self.notifications.truncate(40);
        }
    }

    // unread_notification_count(&self) -> usize
    // └── counts how many notifications haven't been read yet for the bell badge
    pub fn unread_notification_count(&self) -> usize {
        self.notifications.iter().filter(|n| !n.read).count()
    }
}

#[cfg(test)]
mod tests {
    use super::{prune_synced_chat_entries, ChatUiEntry, ChatUiRole};
    use crate::domain::ChatRow;

    #[test]
    fn prunes_only_synced_user_and_assistant_entries() {
        let mut local = vec![
            ChatUiEntry {
                role: ChatUiRole::User,
                content: "hello".to_string(),
                timestamp: "18:36".to_string(),
                created_unix: 1000.0,
                mood: String::new(),
                detail: String::new(),
            },
            ChatUiEntry {
                role: ChatUiRole::Assistant,
                content: "hi there".to_string(),
                timestamp: "18:36".to_string(),
                created_unix: 1002.0,
                mood: "chill".to_string(),
                detail: String::new(),
            },
            ChatUiEntry {
                role: ChatUiRole::System,
                content: "/help".to_string(),
                timestamp: "18:36".to_string(),
                created_unix: 1003.0,
                mood: String::new(),
                detail: String::new(),
            },
            ChatUiEntry {
                role: ChatUiRole::User,
                content: "still pending".to_string(),
                timestamp: "18:37".to_string(),
                created_unix: 1010.0,
                mood: String::new(),
                detail: String::new(),
            },
        ];
        let persisted = vec![
            ChatRow {
                id: 1,
                channel_id: "chats".to_string(),
                role: "user".to_string(),
                content: "hello".to_string(),
                created_at: 1000.5,
            },
            ChatRow {
                id: 2,
                channel_id: "chats".to_string(),
                role: "assistant".to_string(),
                content: "hi there".to_string(),
                created_at: 1002.5,
            },
        ];
        prune_synced_chat_entries(&mut local, &persisted);
        assert_eq!(local.len(), 2);
        assert_eq!(local[0].role, ChatUiRole::System);
        assert_eq!(local[1].content, "still pending");
    }

    #[test]
    fn notification_push_unread_and_clear_work() {
        let mut st = super::AppState::new(
            crate::services::config_service::AppConfig::default(),
            Vec::new(),
        );
        assert_eq!(st.unread_notification_count(), 0);
        st.push_notification(
            super::NotificationKind::Update,
            "Update v0.2.0",
            "Available now",
            super::NotificationAction::OpenSettingsSection("updates".to_string()),
        );
        st.push_notification(
            super::NotificationKind::Error,
            "DB Error",
            "Timeout",
            super::NotificationAction::None,
        );
        assert_eq!(st.notifications.len(), 2);
        assert_eq!(st.unread_notification_count(), 2);
        assert_eq!(st.notifications[0].title, "DB Error");
        st.notifications.clear();
        assert_eq!(st.unread_notification_count(), 0);
    }
}
