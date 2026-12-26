// central app state facade re-exporting navigation, chat, and notification types

pub mod app_state;
pub mod chat_state;
pub mod navigation_types;
pub mod notification_state;

pub use app_state::AppState;
pub use chat_state::{pruneSyncedChatEntries, ChatUiEntry, ChatUiRole};
pub use navigation_types::{
    CustomizeSection, OverviewPopup, Route, ServerSubView, UpdateState, UsageRange,
};
#[allow(unused_imports)]
pub use notification_state::{NotificationAction, NotificationItem, NotificationKind};

#[cfg(test)]
mod tests {
    use super::{pruneSyncedChatEntries, AppState, ChatUiEntry, ChatUiRole};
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
        pruneSyncedChatEntries(&mut local, &persisted);
        assert_eq!(local.len(), 2);
        assert_eq!(local[0].role, ChatUiRole::System);
        assert_eq!(local[1].content, "still pending");
    }

    #[test]
    fn notification_push_unread_and_clear_work() {
        let mut st = AppState::new(
            crate::services::config::AppConfig::default(),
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
