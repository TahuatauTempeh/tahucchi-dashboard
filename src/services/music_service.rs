use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

// --- AUDIO FILE DISCOVERY ---
const AUDIO_EXTS: &[&str] = &["wav", "mp3", "m4a", "aac", "ogg", "flac"];

pub fn is_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| AUDIO_EXTS.contains(&ext.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

// Finds the bundled assets/music folder whether running from cargo or a packaged app
pub fn find_music_dir() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("assets/music"));
        candidates.push(cwd.join("../assets/music"));
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent().map(Path::to_path_buf);
        for _ in 0..5 {
            if let Some(d) = dir {
                candidates.push(d.join("assets/music"));
                candidates.push(d.join("Resources/assets/music"));
                dir = d.parent().map(Path::to_path_buf);
            }
        }
    }
    candidates.into_iter().find(|p| p.is_dir())
}

pub fn scan_music_dir(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut tracks: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_file() && is_audio_file(p))
        .collect();
    tracks.sort();
    tracks
}

// Opens a native folder picker so users can choose their own music library directory
pub fn pick_music_folder_dialog() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let out = Command::new("osascript")
            .args([
                "-e",
                r#"POSIX path of (choose folder with prompt "Select your background music folder")"#,
            ])
            .output()
            .ok()?;
        if out.status.success() {
            let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !p.is_empty() {
                return Some(p);
            }
        }
        None
    }
    #[cfg(target_os = "windows")]
    {
        let script = r#"Add-Type -AssemblyName System.Windows.Forms; $f = New-Object System.Windows.Forms.FolderBrowserDialog; if($f.ShowDialog() -eq 'OK'){ $f.SelectedPath }"#;
        let out = Command::new("powershell")
            .args(["-NoProfile", "-Command", script])
            .output()
            .ok()?;
        if out.status.success() {
            let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !p.is_empty() {
                return Some(p);
            }
        }
        None
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let out = Command::new("zenity")
            .args(["--file-selection", "--directory"])
            .output()
            .ok()?;
        if out.status.success() {
            let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !p.is_empty() {
                return Some(p);
            }
        }
        None
    }
}

// --- BACKGROUND MUSIC PLAYER ---
// Plays tracks cleanly in the background using the OS native audio runner
pub struct MusicPlayer {
    pub custom_dir: String,
    pub music_dir: Option<PathBuf>,
    pub tracks: Vec<PathBuf>,
    pub current_index: usize,
    pub playing: bool,
    pub volume: f32,
    child: Option<Child>,
}

impl MusicPlayer {
    pub fn new(volume: f32, custom_dir: String) -> Self {
        let mut player = Self {
            custom_dir,
            music_dir: None,
            tracks: Vec::new(),
            current_index: 0,
            playing: false,
            volume: volume.clamp(0.0, 1.0),
            child: None,
        };
        player.rescan();
        player
    }

    pub fn set_custom_dir(&mut self, dir: String) {
        self.stop();
        self.custom_dir = dir;
        self.rescan();
    }

    pub fn rescan(&mut self) {
        let custom = self.custom_dir.trim();
        let active_dir = if !custom.is_empty() && Path::new(custom).is_dir() {
            Some(PathBuf::from(custom))
        } else {
            find_music_dir()
        };
        self.tracks = active_dir
            .as_deref()
            .map(scan_music_dir)
            .unwrap_or_default();
        self.music_dir = active_dir;
        if self.current_index >= self.tracks.len() {
            self.current_index = 0;
        }
    }

    pub fn current_track_name(&self) -> String {
        self.tracks
            .get(self.current_index)
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| "No audio files in selected folder".to_string())
    }

    pub fn toggle_play(&mut self) {
        if self.playing {
            self.stop();
        } else {
            self.play_current();
        }
    }

    pub fn next_track(&mut self) {
        if self.tracks.is_empty() {
            return;
        }
        self.current_index = (self.current_index + 1) % self.tracks.len();
        if self.playing {
            self.play_current();
        }
    }

    pub fn prev_track(&mut self) {
        if self.tracks.is_empty() {
            return;
        }
        self.current_index = if self.current_index == 0 {
            self.tracks.len() - 1
        } else {
            self.current_index - 1
        };
        if self.playing {
            self.play_current();
        }
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        if self.playing {
            self.play_current();
        }
    }

    pub fn play_current(&mut self) {
        self.stop_child_only();
        let Some(track) = self.tracks.get(self.current_index).cloned() else {
            self.playing = false;
            return;
        };
        if let Ok(child) = spawn_audio_process(&track, self.volume) {
            self.child = Some(child);
            self.playing = true;
        } else {
            self.playing = false;
        }
    }

    pub fn stop(&mut self) {
        self.playing = false;
        self.stop_child_only();
    }

    fn stop_child_only(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    // Checks if the current song ended and auto-advances to the next one
    pub fn poll(&mut self) {
        if !self.playing {
            return;
        }
        let finished = match self.child.as_mut() {
            Some(c) => matches!(c.try_wait(), Ok(Some(_)) | Err(_)),
            None => true,
        };
        if finished {
            self.child = None;
            if self.tracks.is_empty() {
                self.playing = false;
            } else {
                self.current_index = (self.current_index + 1) % self.tracks.len();
                self.play_current();
            }
        }
    }
}

impl Drop for MusicPlayer {
    fn drop(&mut self) {
        self.stop();
    }
}

fn spawn_audio_process(path: &Path, volume: f32) -> std::io::Result<Child> {
    #[cfg(target_os = "macos")]
    {
        Command::new("afplay")
            .arg("-v")
            .arg(format!("{volume:.2}"))
            .arg(path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    }
    #[cfg(target_os = "windows")]
    {
        let escaped = path.display().to_string().replace('\'', "''");
        let cmd = format!("(New-Object Media.SoundPlayer '{escaped}').PlaySync()");
        Command::new("powershell")
            .args(["-NoProfile", "-Command", &cmd])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("ffplay")
            .args(["-nodisp", "-autoexit", "-loglevel", "quiet"])
            .arg(path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .or_else(|_| {
                Command::new("aplay")
                    .arg(path)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_audio_extensions_case_insensitively() {
        assert!(is_audio_file(Path::new("theme.WAV")));
        assert!(is_audio_file(Path::new("chill.mp3")));
        assert!(is_audio_file(Path::new("bgm.m4a")));
        assert!(!is_audio_file(Path::new("README.txt")));
    }
}
