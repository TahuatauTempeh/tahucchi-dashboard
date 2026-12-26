// independent dialogue voice clip player and fire-and-forget sfx helper

use crate::services::audio::audio_files::perceptualGain;
#[cfg(target_os = "macos")]
use crate::services::audio::music_player::macos_jxa_player;
#[cfg(target_os = "windows")]
use crate::services::audio::music_player::windows_ps_player;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};

// lightweight player for bundled dialogue voice lines running separately from bgm
pub struct DialogueVoicePlayer {
    child: Arc<Mutex<Option<(Child, Option<ChildStdin>)>>>,
}

impl DialogueVoicePlayer {
    // fn new()
    // └── creates an idle voice clip player
    pub fn new() -> Self {
        Self {
            child: Arc::new(Mutex::new(None)),
        }
    }

    // fn play_bytes(&self, clip_idx: usize, bytes: &[u8], volume: f32)
    // └── caches clip bytes in temp storage and plays them with live volume control
    pub fn play_bytes(&self, clip_idx: usize, bytes: &[u8], volume: f32) {
        if bytes.is_empty() {
            return;
        }
        self.stop();

        let temp_path = std::env::temp_dir().join(format!("tahu_voice_{clip_idx}.m4a"));
        let needs_write = match fs::metadata(&temp_path) {
            Ok(meta) => meta.len() != bytes.len() as u64,
            Err(_) => true,
        };
        if needs_write && fs::write(&temp_path, bytes).is_err() {
            return;
        }

        let gain = perceptualGain(volume);
        if let Ok(mut process_child) = spawnLiveVoiceProcess(&temp_path, gain) {
            let stdin = process_child.stdin.take();
            if let Ok(mut guard) = self.child.lock() {
                *guard = Some((process_child, stdin));
            }
        }
    }

    // fn set_volume(&self, volume: f32)
    // └── updates volume live on any currently playing voice clip
    pub fn set_volume(&self, volume: f32) {
        let gain = perceptualGain(volume);
        if let Ok(mut guard) = self.child.lock() {
            if let Some((ref mut child, ref mut stdin_opt)) = *guard {
                if matches!(child.try_wait(), Ok(None)) {
                    if let Some(ref mut stdin) = stdin_opt {
                        let _ = stdin.write_all(format!("vol {gain:.3}\n").as_bytes());
                        let _ = stdin.flush();
                    }
                }
            }
        }
    }

    // fn stop(&self)
    // └── quits and reaps the active voice clip process if running
    pub fn stop(&self) {
        if let Ok(mut guard) = self.child.lock() {
            if let Some((mut child, mut stdin_opt)) = guard.take() {
                if let Some(mut stdin) = stdin_opt.take() {
                    let _ = stdin.write_all(b"quit\n");
                    let _ = stdin.flush();
                }
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
}

impl Default for DialogueVoicePlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for DialogueVoicePlayer {
    fn drop(&mut self) {
        self.stop();
    }
}

// fn spawnLiveVoiceProcess(path: &Path, gain: f32)
// └── launches the platform helper process for a voice clip
fn spawnLiveVoiceProcess(path: &Path, gain: f32) -> std::io::Result<Child> {
    let clamped = gain.clamp(0.0, 1.0);
    #[cfg(target_os = "macos")]
    {
        Command::new("osascript")
            .args(["-l", "JavaScript", "-e", macos_jxa_player])
            .env("TAHU_AUDIO_PATH", path)
            .env("TAHU_AUDIO_VOL", format!("{clamped:.3}"))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    }
    #[cfg(target_os = "windows")]
    {
        Command::new("powershell")
            .args(["-NoProfile", "-Command", windows_ps_player])
            .env("TAHU_AUDIO_PATH", path)
            .env("TAHU_AUDIO_VOL", format!("{clamped:.3}"))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = clamped;
        Command::new("ffplay")
            .args(["-nodisp", "-autoexit", "-loglevel", "quiet"])
            .arg(path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    }
}

// fn playSfxBytes(clip_name: &str, bytes: &[u8], volume: f32)
// └── plays a short bundled wav sound effect without interrupting music or voice
pub fn playSfxBytes(clip_name: &str, bytes: &[u8], volume: f32) {
    if bytes.is_empty() || volume <= 0.001 {
        return;
    }

    let temp_path = std::env::temp_dir().join(format!("tahu_sfx_{clip_name}.wav"));
    let needs_write = match fs::metadata(&temp_path) {
        Ok(meta) => meta.len() != bytes.len() as u64,
        Err(_) => true,
    };
    if needs_write && fs::write(&temp_path, bytes).is_err() {
        return;
    }

    let gain = perceptualGain(volume);
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("afplay")
            .args(["-v", &format!("{gain:.3}")])
            .arg(&temp_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let script = r#"
Add-Type -AssemblyName PresentationCore
$mp = New-Object System.Windows.Media.MediaPlayer
$mp.Open([Uri]$env:TAHU_SFX_PATH)
$vol = 0.7
[double]::TryParse($env:TAHU_SFX_VOL, [ref]$vol) | Out-Null
$mp.Volume = [Math]::Max(0.0, [Math]::Min(1.0, $vol))
$mp.Play()
Start-Sleep -Milliseconds 450
$mp.Stop(); $mp.Close()
"#;
        let _ = Command::new("powershell")
            .args(["-NoProfile", "-Command", script])
            .env("TAHU_SFX_PATH", &temp_path)
            .env("TAHU_SFX_VOL", format!("{gain:.3}"))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = gain;
        let _ = Command::new("ffplay")
            .args(["-nodisp", "-autoexit", "-loglevel", "quiet"])
            .arg(&temp_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .or_else(|_| {
                Command::new("aplay")
                    .arg(&temp_path)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
            });
    }
}
