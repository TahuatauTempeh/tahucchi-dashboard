// --- FILE PURPOSE ---
// App configuration (config.json) and bot .env file manager.
// Stores dashboard preferences in per-user app data, provides serde default helpers,
// and parses/edits .env lines while masking secret keys in the UI.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

fn default_refresh_interval_secs() -> u64 {
    15
}

fn default_tab_name() -> String {
    "Overview".to_string()
}

fn default_fetch_discord_meta() -> bool {
    true
}

fn default_mascot_size() -> f32 {
    96.0
}

fn default_mascot_pixelated() -> bool {
    true
}

fn default_master_volume() -> f32 {
    1.0
}

fn default_sound_volume() -> f32 {
    0.8
}

fn default_voice_volume() -> f32 {
    0.9
}

fn default_music_volume() -> f32 {
    0.5
}

fn default_mascot_outline_only() -> bool {
    true
}

fn default_mascot_outline_intensity() -> f32 {
    0.65
}

fn default_mascot_pixel_res() -> u32 {
    42
}

fn default_custom_pixel_cursor() -> bool {
    true
}

fn default_chat_mode() -> String {
    "cloud".to_string()
}

fn default_chat_show_timestamps() -> bool {
    true
}

fn default_chat_play_sfx() -> bool {
    true
}

// --- APP CONFIGURATION ---
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppConfig {
    pub theme: String,
    pub tahucchi_dir: String,
    pub daily_token_budget: i64,
    #[serde(default = "default_refresh_interval_secs")]
    pub refresh_interval_secs: u64,
    #[serde(default = "default_tab_name")]
    pub default_tab: String,
    #[serde(default = "default_fetch_discord_meta")]
    pub fetch_discord_meta: bool,
    #[serde(default)]
    pub mascot_path: String,
    #[serde(default)]
    pub mascot_use_cube: bool,
    #[serde(default = "default_mascot_size")]
    pub mascot_size: f32,
    #[serde(default)]
    pub mascot_remove_bg: bool,
    #[serde(default = "default_mascot_pixelated")]
    pub mascot_pixelated: bool,
    #[serde(default = "default_mascot_outline_only")]
    pub mascot_outline_only: bool,
    #[serde(default = "default_mascot_outline_intensity")]
    pub mascot_outline_intensity: f32,
    #[serde(default = "default_mascot_pixel_res")]
    pub mascot_pixel_res: u32,
    #[serde(default = "default_custom_pixel_cursor")]
    pub custom_pixel_cursor: bool,
    #[serde(default)]
    pub music_dir_override: String,
    #[serde(default = "default_master_volume")]
    pub master_volume: f32,
    #[serde(default = "default_sound_volume")]
    pub sound_volume: f32,
    #[serde(default = "default_voice_volume")]
    pub voice_volume: f32,
    #[serde(default = "default_music_volume")]
    pub music_volume: f32,
    #[serde(default = "default_chat_mode")]
    pub chat_mode: String,
    #[serde(default)]
    pub chat_show_details: bool,
    #[serde(default = "default_chat_show_timestamps")]
    pub chat_show_timestamps: bool,
    #[serde(default = "default_chat_play_sfx")]
    pub chat_play_sfx: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: "Tahu Cream".to_string(),
            tahucchi_dir: detect_tahucchi_dir()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|| "../Tahucchi".to_string()),
            daily_token_budget: 500_000,
            refresh_interval_secs: default_refresh_interval_secs(),
            default_tab: default_tab_name(),
            fetch_discord_meta: default_fetch_discord_meta(),
            mascot_path: String::new(),
            mascot_use_cube: false,
            mascot_size: default_mascot_size(),
            mascot_remove_bg: false,
            mascot_pixelated: default_mascot_pixelated(),
            mascot_outline_only: default_mascot_outline_only(),
            mascot_outline_intensity: default_mascot_outline_intensity(),
            mascot_pixel_res: default_mascot_pixel_res(),
            custom_pixel_cursor: default_custom_pixel_cursor(),
            music_dir_override: String::new(),
            master_volume: default_master_volume(),
            sound_volume: default_sound_volume(),
            voice_volume: default_voice_volume(),
            music_volume: default_music_volume(),
            chat_mode: default_chat_mode(),
            chat_show_details: false,
            chat_show_timestamps: default_chat_show_timestamps(),
            chat_play_sfx: default_chat_play_sfx(),
        }
    }
}

pub fn detect_tahucchi_dir() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("../Tahucchi"));
        candidates.push(cwd.join("Tahucchi"));
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent().map(Path::to_path_buf);
        for _ in 0..5 {
            if let Some(d) = dir {
                candidates.push(d.join("../Tahucchi"));
                candidates.push(d.join("Tahucchi"));
                dir = d.parent().map(Path::to_path_buf);
            }
        }
    }
    for cand in candidates {
        if cand.join("bot.py").is_file() {
            if let Ok(canon) = fs::canonicalize(&cand) {
                return Some(canon);
            }
            return Some(cand);
        }
    }
    None
}

impl AppConfig {
    /// Returns the primary config location: dev repo root during `cargo run`, or per-user app data when packaged.
    pub fn config_file_path() -> PathBuf {
        if let Ok(cwd) = std::env::current_dir() {
            if cwd.join("Cargo.toml").is_file() {
                return cwd.join("dashboard_config.json");
            }
        }
        #[cfg(target_os = "macos")]
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("Tahu")
                .join("dashboard_config.json");
        }
        #[cfg(target_os = "windows")]
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata)
                .join("Tahu")
                .join("dashboard_config.json");
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join(".config")
                .join("tahu")
                .join("dashboard_config.json");
        }
        Self::legacy_exe_config_path().unwrap_or_else(|| PathBuf::from("dashboard_config.json"))
    }

    fn legacy_exe_config_path() -> Option<PathBuf> {
        std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|p| p.join("dashboard_config.json")))
    }

    pub fn load() -> Self {
        let primary = Self::config_file_path();
        let raw = fs::read_to_string(&primary).or_else(|_| {
            Self::legacy_exe_config_path()
                .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "missing"))
                .and_then(fs::read_to_string)
        });
        if let Ok(raw) = raw {
            if let Ok(mut cfg) = serde_json::from_str::<Self>(&raw) {
                if !Path::new(&cfg.tahucchi_dir).join("bot.py").is_file() {
                    if let Some(found) = detect_tahucchi_dir() {
                        cfg.tahucchi_dir = found.to_string_lossy().to_string();
                    }
                }
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_file_path();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }

    pub fn env_path(&self) -> PathBuf {
        Path::new(&self.tahucchi_dir).join(".env")
    }

    pub fn sqlite_path(&self) -> PathBuf {
        Path::new(&self.tahucchi_dir).join("tahucchi_memory.db")
    }

    pub fn effective_music_volume(&self) -> f32 {
        (self.master_volume * self.music_volume).clamp(0.0, 1.0)
    }

    pub fn effective_voice_volume(&self) -> f32 {
        (self.master_volume * self.voice_volume).clamp(0.0, 1.0)
    }

    pub fn effective_sound_volume(&self) -> f32 {
        (self.master_volume * self.sound_volume).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EnvLine {
    Raw(String),
    Entry(EnvEntry),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnvEntry {
    pub key: String,
    pub value: String,
    pub is_secret: bool,
}

pub fn is_secret_key(key: &str) -> bool {
    let upper = key.to_ascii_uppercase();
    upper.contains("KEY")
        || upper.contains("TOKEN")
        || upper.contains("SECRET")
        || upper.contains("PASSWORD")
        || upper == "DATABASE_URL"
}

pub fn parse_env_str(raw: &str) -> Vec<EnvLine> {
    let mut lines = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            lines.push(EnvLine::Raw(line.to_string()));
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim().to_string();
            let mut val = v.trim().to_string();
            if (val.starts_with('"') && val.ends_with('"') && val.len() >= 2)
                || (val.starts_with('\'') && val.ends_with('\'') && val.len() >= 2)
            {
                val = val[1..val.len() - 1].to_string();
            }
            let secret = is_secret_key(&key);
            lines.push(EnvLine::Entry(EnvEntry {
                key,
                value: val,
                is_secret: secret,
            }));
        } else {
            lines.push(EnvLine::Raw(line.to_string()));
        }
    }
    lines
}

pub fn format_env_lines(lines: &[EnvLine]) -> String {
    let mut out = String::new();
    for line in lines {
        match line {
            EnvLine::Raw(raw) => {
                out.push_str(raw);
                out.push('\n');
            }
            EnvLine::Entry(entry) => {
                let needs_quotes = entry.value.contains(' ') || entry.value.contains('#');
                if needs_quotes {
                    out.push_str(&format!("{}=\"{}\"\n", entry.key, entry.value));
                } else {
                    out.push_str(&format!("{}={}\n", entry.key, entry.value));
                }
            }
        }
    }
    out
}

pub fn load_env_file(path: &Path) -> Result<Vec<EnvLine>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    Ok(parse_env_str(&raw))
}

pub fn save_env_file(path: &Path, lines: &[EnvLine]) -> Result<(), String> {
    let out = format_env_lines(lines);
    let tmp = path.with_extension("env.tmp");
    fs::write(&tmp, out).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())
}

pub fn find_env_value(lines: &[EnvLine], key: &str) -> Option<String> {
    for line in lines {
        if let EnvLine::Entry(entry) = line {
            if entry.key == key && !entry.value.trim().is_empty() {
                return Some(entry.value.trim().to_string());
            }
        }
    }
    None
}

pub fn upsert_env_value(lines: &mut Vec<EnvLine>, key: &str, value: &str) {
    let trimmed_key = key.trim();
    if trimmed_key.is_empty() {
        return;
    }
    for line in lines.iter_mut() {
        if let EnvLine::Entry(entry) = line {
            if entry.key == trimmed_key {
                entry.value = value.to_string();
                return;
            }
        }
    }
    lines.push(EnvLine::Entry(EnvEntry {
        key: trimmed_key.to_string(),
        value: value.to_string(),
        is_secret: is_secret_key(trimmed_key),
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_parsing_and_secret_detection_round_trip() {
        let sample = "# Comment\nGROQ_API_KEY=dummy_api_key_123\nBRAIN_MODE=\"cloud\"\n";
        let lines = parse_env_str(sample);
        assert_eq!(find_env_value(&lines, "GROQ_API_KEY").as_deref(), Some("dummy_api_key_123"));
        assert_eq!(find_env_value(&lines, "BRAIN_MODE").as_deref(), Some("cloud"));
        assert!(is_secret_key("GROQ_API_KEY"));
        assert!(is_secret_key("DATABASE_URL"));
        assert!(!is_secret_key("BRAIN_MODE"));

        let saved = format_env_lines(&lines);
        let reparsed = parse_env_str(&saved);
        assert_eq!(lines, reparsed);

        let mut mutable = reparsed;
        upsert_env_value(&mut mutable, "BRAIN_MODE", "local");
        assert_eq!(find_env_value(&mutable, "BRAIN_MODE").as_deref(), Some("local"));
        upsert_env_value(&mut mutable, "CUSTOM_NEW_TOKEN", "abc");
        assert_eq!(find_env_value(&mutable, "CUSTOM_NEW_TOKEN").as_deref(), Some("abc"));
        assert!(matches!(
            mutable.last(),
            Some(EnvLine::Entry(e)) if e.key == "CUSTOM_NEW_TOKEN" && e.is_secret
        ));
    }

    #[test]
    fn effective_volumes_scale_by_master_and_clamp() {
        let mut cfg = AppConfig::default();
        cfg.master_volume = 0.5;
        cfg.music_volume = 0.6;
        cfg.voice_volume = 0.8;
        cfg.sound_volume = 0.4;
        assert!((cfg.effective_music_volume() - 0.3).abs() < 1e-6);
        assert!((cfg.effective_voice_volume() - 0.4).abs() < 1e-6);
        assert!((cfg.effective_sound_volume() - 0.2).abs() < 1e-6);

        cfg.master_volume = 2.0;
        cfg.voice_volume = 1.5;
        assert_eq!(cfg.effective_voice_volume(), 1.0);
        cfg.master_volume = -0.5;
        assert_eq!(cfg.effective_music_volume(), 0.0);
    }
}
