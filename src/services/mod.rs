// service layer exports grouped by responsibility

pub mod audio;
pub mod chat;
pub mod config;
pub mod database;
pub mod discord;
pub mod github;
pub mod mascot;
pub mod process;

// temporary module name aliases until phase 5 updates all callers
#[allow(unused_imports)]
pub use audio as music_service;
#[allow(unused_imports)]
pub use chat as chat_service;
#[allow(unused_imports)]
pub use config as config_service;
#[allow(unused_imports)]
pub use database as db_repository;
#[allow(unused_imports)]
pub use discord as discord_api;
#[allow(unused_imports)]
pub use github as github_service;
#[allow(unused_imports)]
pub use mascot as mascot_service;
#[allow(unused_imports)]
pub use process as process_service;
