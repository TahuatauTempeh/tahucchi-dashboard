// --- FILE PURPOSE ---
// Defines all AppMessage variants used in our MVU (Model-View-Update) loop.
// Views never mutate backend state directly; they emit these messages instead.

use crate::app::state::{CustomizeSection, OverviewPopup, Route, ServerSubView, UsageRange};

// --- APP EVENTS / MESSAGES ---
// Every UI click sends one of these messages to keep state updates clean
#[derive(Clone, Debug)]
pub enum AppMessage {
    // Navigation, radial menu, and startup sync gate
    Navigate(Route),
    ToggleRadialNav,
    CloseRadialNav,
    DismissStartupSync,
    // Direct Chats tab controls & preferences
    ToggleChatRail,
    SendChatMessage(String),
    SetChatMode(String),
    SetChatShowDetails(bool),
    SetChatShowTimestamps(bool),
    SetChatPlaySfx(bool),
    // Header shortcuts, notifications, Help modal, and bottom Music drawer
    OpenSettingsSection(String),
    ToggleNotificationsPopup,
    CloseNotificationsPopup,
    DismissNotification(u64),
    DismissToast(u64),
    ClearNotifications,
    ClickNotification(u64),
    ToggleHelpModal,
    ToggleMusicDrawer,
    MusicTogglePlay,
    MusicNext,
    MusicPrev,
    // Audio mixer sliders
    SetMasterVolume(f32),
    SetSoundVolume(f32),
    SetVoiceVolume(f32),
    MusicSetVolume(f32),
    MusicSeek(f64),
    MusicRescan,
    PickMusicFolder,
    ResetMusicFolder,
    // Bot folder and dancing mascot widget pickers/effects
    PickBotFolder,
    PickMascotFile,
    SetMascotPath(String),
    ClearMascot,
    ToggleMascotCube(bool),
    SetMascotSize(f32),
    SetMascotRemoveBg(bool),
    SetMascotOutlineOnly(bool),
    SetMascotOutlineIntensity(f32),
    SetMascotPixelated(bool),
    SetMascotPixelRes(u32),
    // Theme, cursor, data refresh, and local bot runner
    SetCustomPixelCursor(bool),
    SelectTheme(String),
    RefreshData,
    StartBot,
    StopBot,
    // Overview Live2D pop-up docks, SFX, and voice lines
    ToggleOverviewPopup(OverviewPopup),
    CloseOverviewPopup,
    PlayPokeSfx { annoyed: bool },
    PlayLive2dVoice(usize),
    ClearLogs,
    // Customize & Settings actions
    SelectCustomizeSection(CustomizeSection),
    ToggleSettingsSection(String),
    SetMood(String),
    ApplyAppSettings,
    AutoDetectBotDir,
    SetRefreshInterval(u64),
    SetDefaultTab(String),
    SetFetchDiscordMeta(bool),
    SetEnvEntry { key: String, value: String },
    AddEnvEntry,
    ToggleSecrets,
    ReloadEnv,
    SaveEnv,
    // Usage graph, updater, and bug reporter
    SetUsageRange(UsageRange),
    CheckForUpdates,
    OpenUrl(String),
    SubmitBugReport,
    // Unified Servers (History + Users) navigation & profile actions
    SelectServer(Option<String>),
    SetServerSubView(ServerSubView),
    SelectChannel(String),
    SelectUser(String),
    ToggleTraitsDropdown,
    ForgiveUser(String),
    RemoveTrait { user_id: String, trait_index: usize },
    AddTrait(String),
}
