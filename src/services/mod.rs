// --- FILE PURPOSE ---
// Services layer entrypoint.
// Exports all infrastructure modules (database, Discord API, LLM chat, config, audio, mascot, GitHub, bot runner).

pub mod chat_service;
pub mod config_service;
pub mod db_repository;
pub mod discord_api;
pub mod github_service;
pub mod mascot_service;
pub mod music_service;
pub mod process_service;
