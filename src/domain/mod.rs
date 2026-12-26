// domain layer module exports

// split domain model submodules
pub mod chat_models;
pub mod system_models;
pub mod usage_models;
pub mod user_models;

// re-export every domain type at crate::domain::* for clean imports
pub use chat_models::ChatRow;
pub use system_models::{DbSnapshot, LogLevel, LogLine, McWorld};
pub use usage_models::{ModelUsage, UsagePoint};
pub use user_models::{DiscordGuild, DiscordUserMeta, UserProfile};
