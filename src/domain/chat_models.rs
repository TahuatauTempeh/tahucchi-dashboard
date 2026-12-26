// chat domain models

// one saved message row from the chat_history table (discord, minecraft, or #chats)
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct ChatRow {
    // database row id
    pub id: i64,
    // channel identifier (discord channel id, "mc:<world>", or "chats")
    pub channel_id: String,
    // sender role ("user" or "assistant")
    pub role: String,
    // message text content
    pub content: String,
    // unix epoch timestamp in seconds
    pub created_at: f64,
}
