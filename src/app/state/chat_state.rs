// local chat bubble types and deduplication helper

use crate::domain::ChatRow;

// sender role for a single bubble rendered in the chats tab
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChatUiRole {
    User,
    Assistant,
    System,
}

// pending local message kept until the matching row arrives from supabase or sqlite
#[derive(Clone, Debug)]
pub struct ChatUiEntry {
    pub role: ChatUiRole,
    pub content: String,
    pub timestamp: String,
    pub created_unix: f64,
    pub mood: String,
    pub detail: String,
}

// fn pruneSyncedChatEntries(local: &mut Vec<ChatUiEntry>, persisted: &[ChatRow])
// └── drops local pending bubbles once the matching persisted row comes back from the database
pub fn pruneSyncedChatEntries(local: &mut Vec<ChatUiEntry>, persisted: &[ChatRow]) {
    local.retain(|entry| {
        // system command replies are local-only so never prune them
        let want_role = match entry.role {
            ChatUiRole::System => return true,
            ChatUiRole::User => "user",
            ChatUiRole::Assistant => "assistant",
        };

        // trim whitespace so minor formatting differences still match
        let content_trimmed = entry.content.trim();
        !persisted.iter().any(|row| {
            (row.channel_id == "chats" || row.channel_id == "terminal")
                && row.role == want_role
                && row.content.trim() == content_trimmed
                && (row.created_at - entry.created_unix).abs() < 180.0
        })
    });
}
