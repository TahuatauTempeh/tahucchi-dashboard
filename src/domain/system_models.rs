// system, snapshot, and console log domain models

// imports for lookup maps and sibling domain structs
use crate::domain::chat_models::ChatRow;
use crate::domain::usage_models::{ModelUsage, UsagePoint};
use crate::domain::user_models::{DiscordGuild, DiscordUserMeta, UserProfile};
use std::collections::HashMap;

// tracked minecraft world entry from the mc_worlds table
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct McWorld {
    // unique world identifier
    pub world_id: String,
    // display name of the minecraft world
    pub world_name: String,
    // hosting mode (for example singleplayer or server)
    pub host_type: String,
    // unix epoch timestamp when last active
    pub last_seen: f64,
}

// complete snapshot returned by the background database worker on every refresh
#[derive(Clone, Debug, Default)]
pub struct DbSnapshot {
    // true when the database connection succeeded
    pub connected: bool,
    // short label describing the active backend ("Supabase (PostgreSQL)" or "SQLite")
    pub backend_label: String,
    // latest connection or query error message if any
    pub error: Option<String>,
    // tahucchi's current active mood
    pub mood: String,
    // unix epoch timestamp for the next scheduled mood shift
    pub mood_next_shift: f64,
    // hostname where the bot heartbeat was last recorded
    pub bot_host: String,
    // unix epoch timestamp of the latest bot heartbeat
    pub bot_heartbeat_at: f64,
    // recent chat history rows
    pub messages: Vec<ChatRow>,
    // tracked user profiles sorted with creator first
    pub profiles: Vec<UserProfile>,
    // tracked minecraft worlds
    pub worlds: Vec<McWorld>,
    // per-model usage totals for today
    pub today_usage: Vec<ModelUsage>,
    // per-model usage totals for the last 7 days
    pub week_usage: Vec<ModelUsage>,
    // raw timestamped usage points for the last 90 days
    pub usage_history: Vec<UsagePoint>,
    // total row count in chat_history
    pub total_messages_count: i64,
    // map from channel id to friendly discord channel name
    pub channel_names: HashMap<String, String>,
    // map from channel id to parent discord guild id
    pub channel_guilds: HashMap<String, String>,
    // cached discord api metadata keyed by user id
    pub discord_users: HashMap<String, DiscordUserMeta>,
    // cached discord api profile for the bot account itself
    pub bot_profile: Option<DiscordUserMeta>,
    // discord servers where the bot is present
    pub guilds: Vec<DiscordGuild>,
}

// category tags used to color-code lines in the local bot console
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LogLevel {
    // normal informational log output
    Info,
    // error, exception, or traceback output
    Error,
    // voice call or tts/stt log output
    Voice,
    // minecraft bridge log output
    Mc,
}

// single timestamped console line captured from the local bot process
#[derive(Clone, Debug)]
pub struct LogLine {
    // clock timestamp formatted as HH:MM:SS
    pub timestamp: String,
    // severity/category tag for color coding
    pub level: LogLevel,
    // raw log line text
    pub text: String,
}
