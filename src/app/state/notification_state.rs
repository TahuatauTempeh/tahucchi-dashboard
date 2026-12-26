// notification center item types and click actions

use std::time::Instant;

// severity or category tag shown on bell notifications and top toasts
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NotificationKind {
    Info,
    Warning,
    Error,
    Update,
}

// optional navigation action triggered when clicking a notification
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NotificationAction {
    None,
    OpenSettingsSection(String),
}

// single saved notification record that also drives its temporary swipeable toast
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
