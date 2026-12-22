// --- FILE PURPOSE ---
// Domain layer entrypoint.
// Re-exports the pure data structs shared between services, app state, and UI views.

pub mod models;

pub use models::{
    ChatRow, DbSnapshot, DiscordGuild, DiscordUserMeta, LogLevel, LogLine, McWorld, ModelUsage,
    UsagePoint, UserProfile,
};
