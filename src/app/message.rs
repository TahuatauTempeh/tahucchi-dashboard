// defines every app message emitted by ui views in the mvu loop

use crate::app::state::{CustomizeSection, OverviewPopup, Route, ServerSubView, UsageRange};

// all actions that ui widgets can emit without mutating backend state directly
#[derive(Clone, Debug)]
pub enum AppMessage {
    // navigation, radial menu, and startup sync gate
    Navigate(Route),
    ToggleRadialNav,
    CloseRadialNav,
    DismissStartupSync,

    // direct chats tab controls and preferences
    ToggleChatRail,
    SendChatMessage(String),
    SetChatMode(String),
    SetChatShowDetails(bool),
    SetChatShowTimestamps(bool),
    SetChatPlaySfx(bool),

    // header shortcuts, notifications, help modal, and bottom music drawer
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
    MusicToggleShuffle,

    // audio mixer sliders and folder management
    SetMasterVolume(f32),
    SetSoundVolume(f32),
    SetVoiceVolume(f32),
    MusicSetVolume(f32),
    SetLoadingMusicEnabled(bool),
    SetMusicEnabled(bool),
    MusicSeek(f64),
    MusicRescan,
    PickMusicFolder,
    ResetMusicFolder,

    // bot folder picker and dancing mascot controls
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

    // theme, cursor, data refresh, and local bot process
    SetCustomPixelCursor(bool),
    SelectTheme(String),
    RefreshData,
    StartBot,
    StopBot,

    // overview live2d popups, sound effects, and voice lines
    ToggleOverviewPopup(OverviewPopup),
    CloseOverviewPopup,
    PlayPokeSfx { annoyed: bool },
    PlayLive2dVoice(usize),
    ClearLogs,

    // customize and settings section actions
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

    // usage graph range, updater, and bug reporter
    SetUsageRange(UsageRange),
    CheckForUpdates,
    OpenUrl(String),
    SubmitBugReport,

    // unified servers view navigation and user profile actions
    SelectServer(Option<String>),
    SetServerSubView(ServerSubView),
    SelectChannel(String),
    SelectUser(String),
    ToggleTraitsDropdown,
    ForgiveUser(String),
    RemoveTrait { user_id: String, trait_index: usize },
    AddTrait(String),
}
