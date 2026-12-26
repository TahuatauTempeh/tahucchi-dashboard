// app configuration struct, paths, defaults, and volume scaling

// imports for serde serialization, filesystem access, and path handling
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

// default config value helpers

// fn defaultRefreshIntervalSeconds() -> u64
// └── returns the default 15 second auto-refresh interval
fn defaultRefreshIntervalSeconds() -> u64 {
    15
}

// fn defaultTabName() -> String
// └── returns the default startup tab name
fn defaultTabName() -> String {
    "Overview".to_string()
}

// fn defaultFetchDiscordMeta() -> bool
// └── enables fetching discord avatars and server names by default
fn defaultFetchDiscordMeta() -> bool {
    true
}

// fn defaultMascotSize() -> f32
// └── returns the default dancing mascot widget size in pixels
fn defaultMascotSize() -> f32 {
    96.0
}

// fn defaultMascotPixelated() -> bool
// └── turns on nearest-neighbor pixelation for the mascot by default
fn defaultMascotPixelated() -> bool {
    true
}

// fn defaultMasterVolume() -> f32
// └── returns full master audio volume by default
fn defaultMasterVolume() -> f32 {
    1.0
}

// fn defaultSoundVolume() -> f32
// └── returns default sound effect volume
fn defaultSoundVolume() -> f32 {
    0.8
}

// fn defaultVoiceVolume() -> f32
// └── returns default tahucchi voice clip volume
fn defaultVoiceVolume() -> f32 {
    0.9
}

// fn defaultMusicVolume() -> f32
// └── returns default background music volume
fn defaultMusicVolume() -> f32 {
    0.5
}

// fn defaultMascotOutlineOnly() -> bool
// └── keeps the mascot rendered as a clean outline by default
fn defaultMascotOutlineOnly() -> bool {
    true
}

// fn defaultMascotOutlineIntensity() -> f32
// └── returns default edge sensitivity for the mascot outline filter
fn defaultMascotOutlineIntensity() -> f32 {
    0.65
}

// fn defaultMascotPixelRes() -> u32
// └── returns default pixel grid resolution for the mascot
fn defaultMascotPixelRes() -> u32 {
    42
}

// fn defaultCustomPixelCursor() -> bool
// └── enables the custom pixel mouse cursor by default
fn defaultCustomPixelCursor() -> bool {
    true
}

// fn defaultChatMode() -> String
// └── defaults direct chat backend to cloud api (groq or openrouter)
fn defaultChatMode() -> String {
    "cloud".to_string()
}

// fn defaultChatShowTimestamps() -> bool
// └── shows message timestamps in the chats view by default
fn defaultChatShowTimestamps() -> bool {
    true
}

// fn defaultChatPlaySfx() -> bool
// └── plays a soft sound effect when tahucchi replies by default
fn defaultChatPlaySfx() -> bool {
    true
}

// app configuration struct

// persistent user preferences stored as dashboard_config.json
// field names stay exact so existing saved json configs keep loading cleanly
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppConfig {
    // active color palette name
    pub theme: String,
    // path to the folder containing bot.py and .env
    pub tahucchi_dir: String,
    // daily token quota target shown on the usage tab
    pub daily_token_budget: i64,
    // seconds between automatic background database refreshes (0 = manual)
    #[serde(default = "defaultRefreshIntervalSeconds")]
    pub refresh_interval_secs: u64,
    // starting tab shown after launch
    #[serde(default = "defaultTabName")]
    pub default_tab: String,
    // whether to enrich users, channels, and servers via discord rest api
    #[serde(default = "defaultFetchDiscordMeta")]
    pub fetch_discord_meta: bool,
    // optional custom gif or png path for the dancing mascot
    #[serde(default)]
    pub mascot_path: String,
    // true to render a rotating 3d cube instead of a mascot image
    #[serde(default)]
    pub mascot_use_cube: bool,
    // display size of the mascot widget in logical pixels
    #[serde(default = "defaultMascotSize")]
    pub mascot_size: f32,
    // true to strip flat corner backgrounds from custom mascot images
    #[serde(default)]
    pub mascot_remove_bg: bool,
    // true to apply crisp nearest-neighbor pixelation
    #[serde(default = "defaultMascotPixelated")]
    pub mascot_pixelated: bool,
    // true to draw only the mascot's outline tinted with the theme accent
    #[serde(default = "defaultMascotOutlineOnly")]
    pub mascot_outline_only: bool,
    // edge detection sensitivity between 0.1 and 1.0
    #[serde(default = "defaultMascotOutlineIntensity")]
    pub mascot_outline_intensity: f32,
    // target pixel grid resolution when pixelation is enabled
    #[serde(default = "defaultMascotPixelRes")]
    pub mascot_pixel_res: u32,
    // true to draw our custom pixel cursor instead of the os pointer
    #[serde(default = "defaultCustomPixelCursor")]
    pub custom_pixel_cursor: bool,
    // optional user-selected background music folder path
    #[serde(default)]
    pub music_dir_override: String,
    // global master audio multiplier (0.0 to 1.0)
    #[serde(default = "defaultMasterVolume")]
    pub master_volume: f32,
    // ui and poke sound effect volume (0.0 to 1.0)
    #[serde(default = "defaultSoundVolume")]
    pub sound_volume: f32,
    // tahucchi dialogue voice clip volume (0.0 to 1.0)
    #[serde(default = "defaultVoiceVolume")]
    pub voice_volume: f32,
    // background music playback volume (0.0 to 1.0)
    #[serde(default = "defaultMusicVolume")]
    pub music_volume: f32,
    // direct chat backend mode ("cloud" or "local")
    #[serde(default = "defaultChatMode")]
    pub chat_mode: String,
    // whether to show mood badge and token timing inside chat bubbles
    #[serde(default)]
    pub chat_show_details: bool,
    // whether to display message timestamps in the chats view
    #[serde(default = "defaultChatShowTimestamps")]
    pub chat_show_timestamps: bool,
    // whether to play a poke sound effect on each assistant reply
    #[serde(default = "defaultChatPlaySfx")]
    pub chat_play_sfx: bool,
}

impl Default for AppConfig {
    // fn default() -> Self
    // └── builds sensible first-run defaults using tahu cream and auto-detected bot folder
    fn default() -> Self {
        Self {
            theme: "Tahu Cream".to_string(),
            tahucchi_dir: detectTahucchiDirectory()
                .map(|path| path.to_string_lossy().to_string())
                .unwrap_or_else(|| "../Tahucchi".to_string()),
            daily_token_budget: 500_000,
            refresh_interval_secs: defaultRefreshIntervalSeconds(),
            default_tab: defaultTabName(),
            fetch_discord_meta: defaultFetchDiscordMeta(),
            mascot_path: String::new(),
            mascot_use_cube: false,
            mascot_size: defaultMascotSize(),
            mascot_remove_bg: false,
            mascot_pixelated: defaultMascotPixelated(),
            mascot_outline_only: defaultMascotOutlineOnly(),
            mascot_outline_intensity: defaultMascotOutlineIntensity(),
            mascot_pixel_res: defaultMascotPixelRes(),
            custom_pixel_cursor: defaultCustomPixelCursor(),
            music_dir_override: String::new(),
            master_volume: defaultMasterVolume(),
            sound_volume: defaultSoundVolume(),
            voice_volume: defaultVoiceVolume(),
            music_volume: defaultMusicVolume(),
            chat_mode: defaultChatMode(),
            chat_show_details: false,
            chat_show_timestamps: defaultChatShowTimestamps(),
            chat_play_sfx: defaultChatPlaySfx(),
        }
    }
}

// bot directory detection

// fn detectTahucchiDirectory() -> Option<PathBuf>
// └── searches nearby folders relative to the working directory and binary for bot.py
pub fn detectTahucchiDirectory() -> Option<PathBuf> {
    // collect candidate locations where the sibling bot repo might live
    let mut candidate_paths: Vec<PathBuf> = Vec::new();

    // check relative to the current working directory first
    if let Ok(current_directory) = std::env::current_dir() {
        candidate_paths.push(current_directory.join("../Tahucchi"));
        candidate_paths.push(current_directory.join("Tahucchi"));
    }

    // walk up a few parent directories from the executable for packaged builds
    if let Ok(executable_path) = std::env::current_exe() {
        let mut directory_cursor = executable_path.parent().map(Path::to_path_buf);

        for _ in 0..5 {
            if let Some(directory) = directory_cursor {
                candidate_paths.push(directory.join("../Tahucchi"));
                candidate_paths.push(directory.join("Tahucchi"));
                directory_cursor = directory.parent().map(Path::to_path_buf);
            }
        }
    }

    // return the first folder that actually contains bot.py
    for candidate_path in candidate_paths {
        if candidate_path.join("bot.py").is_file() {
            // resolve symlinks and relative segments when possible
            if let Ok(canonical_path) = fs::canonicalize(&candidate_path) {
                return Some(canonical_path);
            }

            return Some(candidate_path);
        }
    }

    // no bot folder detected
    None
}

impl AppConfig {
    // fn configFilePath() -> PathBuf
    // └── returns dev repo root during cargo run, or per-user app data folder when packaged
    pub fn configFilePath() -> PathBuf {
        // use the project root while developing locally
        if let Ok(current_directory) = std::env::current_dir() {
            if current_directory.join("Cargo.toml").is_file() {
                return current_directory.join("dashboard_config.json");
            }
        }

        // macos per-user application support directory
        #[cfg(target_os = "macos")]
        if let Ok(home_directory) = std::env::var("HOME") {
            return PathBuf::from(home_directory)
                .join("Library")
                .join("Application Support")
                .join("Tahu")
                .join("dashboard_config.json");
        }

        // windows per-user appdata directory
        #[cfg(target_os = "windows")]
        if let Ok(appdata_directory) = std::env::var("APPDATA") {
            return PathBuf::from(appdata_directory)
                .join("Tahu")
                .join("dashboard_config.json");
        }

        // linux xdg config directory
        #[cfg(all(unix, not(target_os = "macos")))]
        if let Ok(home_directory) = std::env::var("HOME") {
            return PathBuf::from(home_directory)
                .join(".config")
                .join("tahu")
                .join("dashboard_config.json");
        }

        // final fallback next to the executable
        Self::legacyExecutableConfigPath()
            .unwrap_or_else(|| PathBuf::from("dashboard_config.json"))
    }

    // fn legacyExecutableConfigPath() -> Option<PathBuf>
    // └── returns the old config path sitting right beside the binary
    fn legacyExecutableConfigPath() -> Option<PathBuf> {
        std::env::current_exe()
            .ok()
            .and_then(|executable| executable.parent().map(|parent| parent.join("dashboard_config.json")))
    }

    // fn load() -> Self
    // └── loads config.json from primary or legacy location, falling back to defaults
    pub fn load() -> Self {
        let primary_path = Self::configFilePath();

        // try primary path first, then legacy executable directory
        let raw_json = fs::read_to_string(&primary_path).or_else(|_| {
            Self::legacyExecutableConfigPath()
                .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "missing"))
                .and_then(fs::read_to_string)
        });

        // parse saved json and re-detect bot folder if the saved path no longer exists
        if let Ok(contents) = raw_json {
            if let Ok(mut parsed_config) = serde_json::from_str::<Self>(&contents) {
                if !Path::new(&parsed_config.tahucchi_dir).join("bot.py").is_file() {
                    if let Some(detected_path) = detectTahucchiDirectory() {
                        parsed_config.tahucchi_dir = detected_path.to_string_lossy().to_string();
                    }
                }

                return parsed_config;
            }
        }

        // use clean defaults on first run or unreadable config
        Self::default()
    }

    // fn save(&self) -> Result<(), String>
    // └── creates parent folders if needed and writes pretty-printed json to disk
    pub fn save(&self) -> Result<(), String> {
        let config_path = Self::configFilePath();

        // make sure the parent directory exists before writing
        if let Some(parent_directory) = config_path.parent() {
            if !parent_directory.as_os_str().is_empty() {
                fs::create_dir_all(parent_directory).map_err(|error| error.to_string())?;
            }
        }

        // serialize with nice formatting so humans can inspect it easily
        let formatted_json = serde_json::to_string_pretty(self).map_err(|error| error.to_string())?;

        // write json text to disk
        fs::write(config_path, formatted_json).map_err(|error| error.to_string())
    }

    // fn envPath(&self) -> PathBuf
    // └── returns the expected path to the bot's .env file
    pub fn envPath(&self) -> PathBuf {
        Path::new(&self.tahucchi_dir).join(".env")
    }

    // fn env_path(&self) -> PathBuf
    // └── compatibility wrapper during incremental refactor
    pub fn env_path(&self) -> PathBuf {
        self.envPath()
    }

    // fn sqlitePath(&self) -> PathBuf
    // └── returns the expected path to the local sqlite fallback database
    pub fn sqlitePath(&self) -> PathBuf {
        Path::new(&self.tahucchi_dir).join("tahucchi_memory.db")
    }

    // fn sqlite_path(&self) -> PathBuf
    // └── compatibility wrapper during incremental refactor
    pub fn sqlite_path(&self) -> PathBuf {
        self.sqlitePath()
    }

    // fn effectiveMusicVolume(&self) -> f32
    // └── multiplies music volume by master volume and clamps into 0.0..=1.0
    pub fn effectiveMusicVolume(&self) -> f32 {
        (self.master_volume * self.music_volume).clamp(0.0, 1.0)
    }

    // fn effective_music_volume(&self) -> f32
    // └── compatibility wrapper during incremental refactor
    #[allow(dead_code)]
    pub fn effective_music_volume(&self) -> f32 {
        self.effectiveMusicVolume()
    }

    // fn effectiveVoiceVolume(&self) -> f32
    // └── multiplies voice volume by master volume and clamps into 0.0..=1.0
    pub fn effectiveVoiceVolume(&self) -> f32 {
        (self.master_volume * self.voice_volume).clamp(0.0, 1.0)
    }

    // fn effective_voice_volume(&self) -> f32
    // └── compatibility wrapper during incremental refactor
    #[allow(dead_code)]
    pub fn effective_voice_volume(&self) -> f32 {
        self.effectiveVoiceVolume()
    }

    // fn effectiveSoundVolume(&self) -> f32
    // └── multiplies sound effect volume by master volume and clamps into 0.0..=1.0
    pub fn effectiveSoundVolume(&self) -> f32 {
        (self.master_volume * self.sound_volume).clamp(0.0, 1.0)
    }

    // fn effective_sound_volume(&self) -> f32
    // └── compatibility wrapper during incremental refactor
    #[allow(dead_code)]
    pub fn effective_sound_volume(&self) -> f32 {
        self.effectiveSoundVolume()
    }
}

// compatibility alias while callers migrate
pub use detectTahucchiDirectory as detect_tahucchi_dir;

// unit tests

#[cfg(test)]
mod tests {
    // bring AppConfig into test scope
    use super::AppConfig;

    // fn effectiveVolumesScaleByMasterAndClamp()
    // └── verifies master volume multiplies all channels and clamps into 0..=1
    #[test]
    fn effective_volumes_scale_by_master_and_clamp() {
        let mut config = AppConfig::default();
        config.master_volume = 0.5;
        config.music_volume = 0.6;
        config.voice_volume = 0.8;
        config.sound_volume = 0.4;

        // check scaled results
        assert!((config.effectiveMusicVolume() - 0.3).abs() < 1e-6);
        assert!((config.effectiveVoiceVolume() - 0.4).abs() < 1e-6);
        assert!((config.effectiveSoundVolume() - 0.2).abs() < 1e-6);

        // check upper and lower clamping
        config.master_volume = 2.0;
        config.voice_volume = 1.5;
        assert_eq!(config.effectiveVoiceVolume(), 1.0);
        config.master_volume = -0.5;
        assert_eq!(config.effectiveMusicVolume(), 0.0);
    }
}
