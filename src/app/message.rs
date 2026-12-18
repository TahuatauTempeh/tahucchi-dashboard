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
    ToggleSecrets,
    ReloadEnv,
    SaveEnv,
    SelectChannel(String),
    SelectUser(String),
    ForgiveUser(String),
    RemoveTrait { user_id: String, trait_index: usize },
    AddTrait(String),
}
