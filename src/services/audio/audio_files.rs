// audio file discovery, native folder dialogs, and timestamp helpers

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

// supported audio file extensions for background music scanning
const audio_extensions: &[&str] = &["wav", "mp3", "m4a", "aac", "ogg", "flac"];

// fn isAudioFile(path: &Path)
// └── returns true when the path has a supported audio extension
pub fn isAudioFile(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| audio_extensions.contains(&ext.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

// fn findMusicDir()
// └── searches common dev and bundled app locations for assets/music
pub fn findMusicDir() -> Option<PathBuf> {
    let mut candidates = Vec::new();

    // check current working directory and parent folder first
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("assets/music"));
        candidates.push(cwd.join("../assets/music"));
    }

    // walk up from the running executable to support packaged app bundles
    if let Ok(exe_path) = std::env::current_exe() {
        let mut current_dir = exe_path.parent().map(Path::to_path_buf);
        for _ in 0..5 {
            if let Some(dir) = current_dir {
                candidates.push(dir.join("assets/music"));
                candidates.push(dir.join("Resources/assets/music"));
                current_dir = dir.parent().map(Path::to_path_buf);
            }
        }
    }

    candidates.into_iter().find(|path| path.is_dir())
}

// fn scanMusicDir(dir: &Path)
// └── returns a sorted list of playable audio files inside dir
pub fn scanMusicDir(dir: &Path) -> Vec<PathBuf> {
    // read directory entries safely
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };

    // collect only regular files with supported extensions
    let mut tracks: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && isAudioFile(path))
        .collect();

    // keep playlist ordering deterministic across runs
    tracks.sort();
    tracks
}

// fn pickFolderDialog(prompt: &str)
// └── opens a native os folder chooser dialog with the given prompt
pub fn pickFolderDialog(prompt: &str) -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        // escape special characters for applescript string literal
        let escaped = prompt.replace('\\', "\\\\").replace('"', "\\\"");
        let script = format!(r#"POSIX path of (choose folder with prompt "{escaped}")"#);
        let output = Command::new("osascript")
            .args(["-e", &script])
            .output()
            .ok()?;
        if output.status.success() {
            let picked = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !picked.is_empty() {
                return Some(picked);
            }
        }
        None
    }
    #[cfg(target_os = "windows")]
    {
        // escape single quotes for powershell string literal
        let escaped = prompt.replace('\'', "''");
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; $f = New-Object System.Windows.Forms.FolderBrowserDialog; $f.Description = '{escaped}'; if($f.ShowDialog() -eq 'OK'){{ $f.SelectedPath }}"
        );
        let output = Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .output()
            .ok()?;
        if output.status.success() {
            let picked = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !picked.is_empty() {
                return Some(picked);
            }
        }
        None
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        // use zenity directory picker on linux
        let output = Command::new("zenity")
            .args(["--file-selection", "--directory", "--title", prompt])
            .output()
            .ok()?;
        if output.status.success() {
            let picked = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !picked.is_empty() {
                return Some(picked);
            }
        }
        None
    }
}

// fn pickMusicFolderDialog()
// └── opens the folder picker specifically titled for background music
pub fn pickMusicFolderDialog() -> Option<String> {
    pickFolderDialog("Select your background music folder")
}

// fn formatMmSs(secs: f64)
// └── formats a duration in seconds as m:ss for the music seek bar
pub fn formatMmSs(secs: f64) -> String {
    if !secs.is_finite() || secs <= 0.0 {
        return "0:00".to_string();
    }

    let total_seconds = secs.round() as u64;
    format!("{}:{:02}", total_seconds / 60, total_seconds % 60)
}

// fn perceptualGain(volume: f32)
// └── maps a linear 0..1 slider to quadratic gain so volume changes feel natural
pub(crate) fn perceptualGain(volume: f32) -> f32 {
    let clamped = volume.clamp(0.0, 1.0);
    clamped * clamped
}
