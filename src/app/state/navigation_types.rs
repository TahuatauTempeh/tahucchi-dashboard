// navigation route enums and view selection types

use crate::services::github::ReleaseInfo;

// top-level pages reachable from the radial menu or header gear button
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
    // ordered routes shown inside the radial navigation wheel
    pub const ALL: &'static [Route] = &[
        Route::Overview,
        Route::Chats,
        Route::Customize,
        Route::Servers,
        Route::Usage,
    ];

    // display labels matching the radial wheel order above
    #[allow(dead_code)]
    pub const LABELS: &'static [&'static str] = &[
        "Overview",
        "Chats",
        "Customize",
        "Servers",
        "Usage",
    ];

    // fn label(self)
    // └── returns the short display name used in headers and tooltips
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

    // fn from_index(index: usize)
    // └── converts a radial navigation slot index back into a route
    pub fn from_index(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or(Route::Overview)
    }

    // fn from_name(name: &str)
    // └── parses a saved default tab name while accepting legacy aliases
    pub fn from_name(name: &str) -> Self {
        match name.trim() {
            "Chats" | "Chat" | "Terminal" => Route::Chats,
            "Customize" => Route::Customize,
            "Servers" | "History" | "Profiles" => Route::Servers,
            "Usage" => Route::Usage,
            _ => Route::Overview,
        }
    }

    // fn nav_index(self)
    // └── maps a main route to its radial menu slot, returning none for settings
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

// sub-sections shown inside the customize page sidebar
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CustomizeSection {
    Mood,
    Models,
    VoiceAndMc,
}

// toggle between history logs and users inside a selected discord server
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ServerSubView {
    History,
    Users,
}

// selectable time windows for the token usage bar chart
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UsageRange {
    Hours24,
    Days7,
    Days14,
    Days30,
    CustomDays(u32),
}

// live status reported by the github releases update checker
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateState {
    Idle,
    Checking,
    UpToDate(String),
    UpdateAvailable(ReleaseInfo),
    Failed(String),
}

// popup drawer currently opened from the bottom dock on overview
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OverviewPopup {
    CloudLogs,
    LocalConsole,
    Grudges,
    Worlds,
}
