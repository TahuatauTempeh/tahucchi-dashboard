// --- FILE PURPOSE ---
// Plain data models for everything the dashboard displays (no UI or database code here).

use std::collections::HashMap;

// One saved message row from the chat_history table (Discord, Minecraft, or #chats)
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct ChatRow {
    pub id: i64,
    pub channel_id: String,
    pub role: String,
    pub content: String,
    pub created_at: f64,
}

// One tracked user from user_profiles (traits, creator flag, grudge status, activity)
#[derive(Clone, Debug)]
pub struct UserProfile {
    pub user_id: String,
    pub username: String,
    pub display_name: String,
    pub traits: String,
    pub is_creator: bool,
    pub is_offended: bool,
    pub offended_reason: String,
    pub message_count: i64,
    pub last_seen: f64,
}

// Tracked Minecraft world entry from the mc_worlds table
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct McWorld {
    pub world_id: String,
    pub world_name: String,
    pub host_type: String,
    pub last_seen: f64,
}

// Aggregated token and rate-limit totals for a single AI model
#[derive(Clone, Debug)]
pub struct ModelUsage {
    pub model: String,
    pub requests: i64,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub total_tokens: i64,
    pub rate_limits: i64,
}

// One timestamped data point plotted on the Usage tab graph
#[derive(Clone, Debug)]
pub struct UsagePoint {
    pub created_at: f64,
    pub total_tokens: i64,
    pub status_code: i64,
}

// Extra profile info fetched live from the Discord REST API
#[derive(Clone, Debug, Default)]
pub struct DiscordUserMeta {
    pub display_name: Option<String>,
    pub username: Option<String>,
    pub is_bot: bool,
    pub accent_color: Option<[u8; 3]>,
    pub avatar_rgba: Option<(usize, usize, Vec<u8>)>,
}

// Discord server metadata (name, icon pixels, and member IDs)
#[derive(Clone, Debug, Default)]
pub struct DiscordGuild {
    pub guild_id: String,
    pub name: String,
    pub icon_rgba: Option<(usize, usize, Vec<u8>)>,
    pub member_ids: Vec<String>,
}

// Full snapshot returned by DbWorker whenever the database refreshes
#[derive(Clone, Debug, Default)]
pub struct DbSnapshot {
    pub connected: bool,
    pub backend_label: String,
    pub error: Option<String>,
    pub mood: String,
    pub mood_next_shift: f64,
    pub bot_host: String,
    pub bot_heartbeat_at: f64,
    pub messages: Vec<ChatRow>,
    pub profiles: Vec<UserProfile>,
    pub worlds: Vec<McWorld>,
    pub today_usage: Vec<ModelUsage>,
    pub week_usage: Vec<ModelUsage>,
    pub usage_history: Vec<UsagePoint>,
    pub total_messages_count: i64,
    pub channel_names: HashMap<String, String>,
    pub channel_guilds: HashMap<String, String>,
    pub discord_users: HashMap<String, DiscordUserMeta>,
    pub bot_profile: Option<DiscordUserMeta>,
    pub guilds: Vec<DiscordGuild>,
}

// Category tags used to color-code lines in the Local Bot Console
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LogLevel {
    Info,
    Error,
    Voice,
    Mc,
}

// Single formatted console line captured from the local bot.py stdout/stderr
#[derive(Clone, Debug)]
pub struct LogLine {
    pub timestamp: String,
    pub level: LogLevel,
    pub text: String,
}
