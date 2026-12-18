use crate::app::state::Route;

#[derive(Clone, Debug)]
pub enum AppMessage {
    Navigate(Route),
    SelectTheme(String),
    RefreshData,
    StartBot,
    StopBot,
    SetOverviewLogMode(bool),
    ClearLogs,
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
    SelectChannel(String),
    SelectUser(String),
    ToggleTraitsDropdown,
    ForgiveUser(String),
    RemoveTrait { user_id: String, trait_index: usize },
    AddTrait(String),
}
