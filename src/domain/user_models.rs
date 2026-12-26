// user and discord guild domain models

// one tracked user from the user_profiles table
#[derive(Clone, Debug)]
pub struct UserProfile {
    // discord user id as text
    pub user_id: String,
    // discord username handle
    pub username: String,
    // display name shown inside the ui
    pub display_name: String,
    // comma-separated remembered traits
    pub traits: String,
    // true only for the bot creator account
    pub is_creator: bool,
    // true when tahucchi is holding a grudge against this user
    pub is_offended: bool,
    // short reason why she is offended
    pub offended_reason: String,
    // total logged message count
    pub message_count: i64,
    // unix epoch timestamp of last activity
    pub last_seen: f64,
}

// extra profile info fetched live from the discord rest api
#[derive(Clone, Debug, Default)]
pub struct DiscordUserMeta {
    // global display name from discord
    pub display_name: Option<String>,
    // username handle from discord
    pub username: Option<String>,
    // whether this discord account is a bot
    pub is_bot: bool,
    // optional banner accent rgb color
    pub accent_color: Option<[u8; 3]>,
    // decoded avatar image stored as (width, height, rgba_bytes)
    pub avatar_rgba: Option<(usize, usize, Vec<u8>)>,
}

// discord server metadata shown in the servers tab
#[derive(Clone, Debug, Default)]
pub struct DiscordGuild {
    // discord guild snowflake id
    pub guild_id: String,
    // human-readable server name
    pub name: String,
    // decoded server icon stored as (width, height, rgba_bytes)
    pub icon_rgba: Option<(usize, usize, Vec<u8>)>,
    // member user ids discovered in this server
    pub member_ids: Vec<String>,
}
