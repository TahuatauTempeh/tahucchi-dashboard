// discord service module exports

// split http client and discord api client submodules
pub mod discord_client;
pub mod http_client;

// re-export discord helpers cleanly at crate::services::discord::*
pub use discord_client::{
    fetchBotGuilds, resolveBotProfile, resolveChannelInfo, resolveUserProfile, ResolvedChannel,
};
pub use http_client::decodeChunked;

// temporary compatibility aliases while callers migrate
#[allow(unused_imports)]
pub use discord_client::{
    fetch_bot_guilds, resolve_bot_profile, resolve_channel_info, resolve_user_profile,
};
pub use http_client::decode_chunked;
