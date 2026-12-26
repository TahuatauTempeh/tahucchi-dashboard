// config service module exports

// split app config and .env file helpers
pub mod app_config;
pub mod env_file;

// re-export everything cleanly at crate::services::config::*
#[allow(unused_imports)]
pub use app_config::{detectTahucchiDirectory, AppConfig};
#[allow(unused_imports)]
pub use env_file::{
    findEnvValue, formatEnvLines, isSecretKey, loadEnvFile, parseEnvString, saveEnvFile,
    upsertEnvValue, EnvEntry, EnvLine,
};

// temporary compatibility aliases while callers migrate
#[allow(unused_imports)]
pub use app_config::detect_tahucchi_dir;
#[allow(unused_imports)]
pub use env_file::{find_env_value, load_env_file, save_env_file, upsert_env_value};
