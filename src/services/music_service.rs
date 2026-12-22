// --- FILE PURPOSE ---
// Cross-platform audio engine for background music, Tahucchi voice lines, and tap SFX.
// Uses a persistent AVAudioPlayer JXA helper (macOS) or MediaPlayer PowerShell helper (Windows)
// so volume sliders update live without restarting the current track.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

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

/// Opens a native OS folder picker with the given prompt text.
pub fn pick_folder_dialog(prompt: &str) -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let escaped = prompt.replace('\\', "\\\\").replace('"', "\\\"");
        let script = format!(r#"POSIX path of (choose folder with prompt "{escaped}")"#);
        let out = Command::new("osascript")
            .args(["-e", &script])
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
        let escaped = prompt.replace('\'', "''");
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; $f = New-Object System.Windows.Forms.FolderBrowserDialog; $f.Description = '{escaped}'; if($f.ShowDialog() -eq 'OK'){{ $f.SelectedPath }}"
        );
        let out = Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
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
            .args(["--file-selection", "--directory", "--title", prompt])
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

pub fn pick_music_folder_dialog() -> Option<String> {
    pick_folder_dialog("Select your background music folder")
}

/// Formats seconds as `m:ss` (e.g. `1:05`) for the music seek bar.
pub fn format_mm_ss(secs: f64) -> String {
    if !secs.is_finite() || secs <= 0.0 {
        return "0:00".to_string();
    }
    let total = secs.round() as u64;
    format!("{}:{:02}", total / 60, total % 60)
}

fn parse_stat_line(line: &str) -> Option<(bool, f64, f64)> {
    let mut parts = line.split_whitespace();
    if parts.next()? != "STAT" {
        return None;
    }
    let playing = parts.next()? == "1";
    let pos: f64 = parts.next()?.parse().ok()?;
    let dur: f64 = parts.next()?.parse().ok()?;
    Some((
        playing,
        if pos.is_finite() { pos.max(0.0) } else { 0.0 },
        if dur.is_finite() { dur.max(0.0) } else { 0.0 },
    ))
}

#[derive(Default, Clone, Copy)]
struct PlaybackMetrics {
    pos: f64,
    dur: f64,
    backend_playing: bool,
    has_started: bool,
}

// --- BACKGROUND MUSIC PLAYER ---
// Plays tracks via a persistent native backend so volume & seek apply live without restarting
pub struct MusicPlayer {
    pub custom_dir: String,
    pub music_dir: Option<PathBuf>,
    pub tracks: Vec<PathBuf>,
    pub current_index: usize,
    pub playing: bool,
    pub paused: bool,
    pub volume: f32,
    pub position_secs: f64,
    pub duration_secs: f64,
    child: Option<Child>,
    child_stdin: Option<ChildStdin>,
    metrics: Arc<Mutex<PlaybackMetrics>>,
    last_stat_poll: Instant,
    fallback_started_at: Instant,
    fallback_offset_secs: f64,
}

impl MusicPlayer {
    pub fn new(volume: f32, custom_dir: String) -> Self {
        let mut player = Self {
            custom_dir,
            music_dir: None,
            tracks: Vec::new(),
            current_index: 0,
            playing: false,
            paused: false,
            volume: volume.clamp(0.0, 1.0),
            position_secs: 0.0,
            duration_secs: 0.0,
            child: None,
            child_stdin: None,
            metrics: Arc::new(Mutex::new(PlaybackMetrics::default())),
            last_stat_poll: Instant::now(),
            fallback_started_at: Instant::now(),
            fallback_offset_secs: 0.0,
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
        if self.child.is_some() && self.playing {
            if self.paused {
                if self.send_command("play") {
                    self.paused = false;
                    self.fallback_started_at = Instant::now();
                } else {
                    self.play_from(self.position_secs);
                }
            } else if self.send_command("pause") {
                self.paused = true;
                self.fallback_offset_secs = self.position_secs;
            } else {
                self.stop();
            }
        } else if self.paused && !self.tracks.is_empty() {
            let resume_at = self.position_secs;
            self.play_from(resume_at);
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
        } else {
            self.position_secs = 0.0;
            self.duration_secs = 0.0;
            self.paused = false;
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
        } else {
            self.position_secs = 0.0;
            self.duration_secs = 0.0;
            self.paused = false;
        }
    }

    /// Updates playback volume live on the active backend without restarting the track.
    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        if self.child.is_some() {
            let gain = perceptual_gain(self.volume);
            let _ = self.send_command(&format!("vol {gain:.3}"));
        }
    }

    /// Jumps playback to `secs` within the current track.
    pub fn seek(&mut self, secs: f64) {
        let clamped = if self.duration_secs > 0.0 {
            secs.clamp(0.0, self.duration_secs)
        } else {
            secs.max(0.0)
        };
        self.position_secs = clamped;
        self.fallback_offset_secs = clamped;
        self.fallback_started_at = Instant::now();

        if self.child.is_some() {
            if !self.send_command(&format!("seek {clamped:.3}")) {
                self.play_from(clamped);
            }
        } else if !self.tracks.is_empty() {
            self.play_from(clamped);
        }
    }

    pub fn play_current(&mut self) {
        self.play_from(0.0);
    }

    fn play_from(&mut self, start_secs: f64) {
        self.stop_child_only();
        let Some(track) = self.tracks.get(self.current_index).cloned() else {
            self.playing = false;
            self.paused = false;
            self.position_secs = 0.0;
            self.duration_secs = 0.0;
            return;
        };

        if let Ok(mut m) = self.metrics.lock() {
            *m = PlaybackMetrics {
                pos: start_secs.max(0.0),
                dur: 0.0,
                backend_playing: false,
                has_started: false,
            };
        }
        self.position_secs = start_secs.max(0.0);
        self.duration_secs = 0.0;
        self.paused = false;
        self.fallback_offset_secs = start_secs.max(0.0);
        self.fallback_started_at = Instant::now();
        self.last_stat_poll = Instant::now();

        if let Ok(mut child) =
            spawn_audio_process(&track, perceptual_gain(self.volume), start_secs.max(0.0))
        {
            self.child_stdin = child.stdin.take();
            if let Some(stdout) = child.stdout.take() {
                let metrics_ref = Arc::clone(&self.metrics);
                thread::spawn(move || {
                    let reader = BufReader::new(stdout);
                    for line in reader.lines().map_while(Result::ok) {
                        if let Some((backend_playing, pos, dur)) = parse_stat_line(&line) {
                            if let Ok(mut m) = metrics_ref.lock() {
                                m.pos = pos;
                                m.dur = dur;
                                m.backend_playing = backend_playing;
                                if backend_playing {
                                    m.has_started = true;
                                }
                            }
                        }
                    }
                });
            }
            if start_secs > 0.05 && supports_live_stdin() {
                let _ = self.send_command(&format!("seek {:.3}", start_secs.max(0.0)));
            }
            self.child = Some(child);
            self.playing = true;
        } else {
            self.playing = false;
        }
    }

    pub fn stop(&mut self) {
        self.playing = false;
        self.paused = false;
        self.position_secs = 0.0;
        self.duration_secs = 0.0;
        self.stop_child_only();
    }

    fn stop_child_only(&mut self) {
        if let Some(mut stdin) = self.child_stdin.take() {
            let _ = stdin.write_all(b"quit\n");
            let _ = stdin.flush();
        }
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    fn send_command(&mut self, cmd: &str) -> bool {
        if !supports_live_stdin() {
            return false;
        }
        if let Some(stdin) = self.child_stdin.as_mut() {
            if stdin.write_all(format!("{cmd}\n").as_bytes()).is_ok() && stdin.flush().is_ok() {
                return true;
            }
        }
        false
    }

    // Polls playback position and auto-advances when the current track finishes
    pub fn poll(&mut self) {
        if !self.playing {
            return;
        }

        if !self.paused && self.last_stat_poll.elapsed() >= Duration::from_millis(250) {
            self.last_stat_poll = Instant::now();
            if supports_live_stdin() {
                let _ = self.send_command("stat");
            } else {
                self.position_secs =
                    self.fallback_offset_secs + self.fallback_started_at.elapsed().as_secs_f64();
            }
        }

        let mut natural_end = false;
        if supports_live_stdin() {
            if let Ok(m) = self.metrics.lock() {
                if m.dur > 0.0 {
                    self.duration_secs = m.dur;
                }
                if m.has_started {
                    self.position_secs = m.pos;
                }
                if !self.paused && m.has_started && !m.backend_playing {
                    natural_end = true;
                }
            }
        }

        let child_exited = match self.child.as_mut() {
            Some(c) => matches!(c.try_wait(), Ok(Some(_)) | Err(_)),
            None => true,
        };

        if child_exited || natural_end {
            self.stop_child_only();
            if self.tracks.is_empty() {
                self.playing = false;
                self.paused = false;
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

const fn supports_live_stdin() -> bool {
    cfg!(any(target_os = "macos", target_os = "windows"))
}

#[cfg(target_os = "macos")]
const MACOS_JXA_PLAYER: &str = r#"
ObjC.import("AVFoundation");
ObjC.import("Foundation");
ObjC.import("stdlib");
var env = $.NSProcessInfo.processInfo.environment;
var path = env.objectForKey("TAHU_AUDIO_PATH").js;
var vol = parseFloat(env.objectForKey("TAHU_AUDIO_VOL").js || "0.5");
var url = $.NSURL.fileURLWithPath(path);
var player = $.AVAudioPlayer.alloc.initWithContentsOfURLError(url, null);
var stdout = $.NSFileHandle.fileHandleWithStandardOutput;
var stdin = $.NSFileHandle.fileHandleWithStandardInput;
function emit(s) {
    stdout.writeData($.NSString.alloc.initWithUTF8String(s + "\n").dataUsingEncoding($.NSUTF8StringEncoding));
}
if (!player || player.isNil()) {
    emit("ERR");
    $.exit(1);
}
player.volume = Math.max(0, Math.min(1, isNaN(vol) ? 0.5 : vol));
player.prepareToPlay;
player.play;
function report() {
    var p = player.playing ? 1 : 0;
    var t = player.currentTime;
    var d = player.duration;
    emit("STAT " + p + " " + t.toFixed(3) + " " + d.toFixed(3));
}
report();
var buf = "";
while (true) {
    var data = stdin.availableData;
    if (data.length === 0) break;
    buf += $.NSString.alloc.initWithDataEncoding(data, $.NSUTF8StringEncoding).js;
    var lines = buf.split("\n");
    buf = lines.pop();
    for (var i = 0; i < lines.length; i++) {
        var line = lines[i].trim();
        if (!line) continue;
        if (line === "stat") {
            report();
        } else if (line.indexOf("vol ") === 0) {
            var v = parseFloat(line.slice(4));
            if (!isNaN(v)) player.setVolume(Math.max(0, Math.min(1, v)));
        } else if (line.indexOf("seek ") === 0) {
            var s = parseFloat(line.slice(5));
            if (!isNaN(s)) {
                player.currentTime = Math.max(0, Math.min(player.duration, s));
                report();
            }
        } else if (line === "pause") {
            player.pause;
            report();
        } else if (line === "play") {
            player.play;
            report();
        } else if (line === "quit") {
            player.stop;
            $.exit(0);
        }
    }
}
"#;

#[cfg(target_os = "windows")]
const WINDOWS_PS_PLAYER: &str = r#"
Add-Type -AssemblyName PresentationCore
$mp = New-Object System.Windows.Media.MediaPlayer
$mp.Open([Uri]$env:TAHU_AUDIO_PATH)
$vol = 0.5
[double]::TryParse($env:TAHU_AUDIO_VOL, [ref]$vol) | Out-Null
$mp.Volume = [Math]::Max(0.0, [Math]::Min(1.0, $vol))
$mp.Play()
$paused = $false
function Write-Stat {
    $pos = $mp.Position.TotalSeconds
    $dur = if ($mp.NaturalDuration.HasTimeSpan) { $mp.NaturalDuration.TimeSpan.TotalSeconds } else { 0.0 }
    $playing = if ($paused) { 0 } elseif ($dur -gt 0.2 -and $pos -ge ($dur - 0.15)) { 0 } else { 1 }
    [Console]::WriteLine(("STAT {0} {1:F3} {2:F3}" -f $playing, $pos, $dur))
    [Console]::Out.Flush()
}
Write-Stat
while ($true) {
    $line = [Console]::In.ReadLine()
    if ($null -eq $line) { break }
    $line = $line.Trim()
    if ($line -eq "stat") { Write-Stat }
    elseif ($line.StartsWith("vol ")) {
        $v = 0.5
        if ([double]::TryParse($line.Substring(4), [ref]$v)) {
            $mp.Volume = [Math]::Max(0.0, [Math]::Min(1.0, $v))
        }
    } elseif ($line.StartsWith("seek ")) {
        $s = 0.0
        if ([double]::TryParse($line.Substring(5), [ref]$s)) {
            $mp.Position = [TimeSpan]::FromSeconds([Math]::Max(0.0, $s))
            Write-Stat
        }
    } elseif ($line -eq "pause") {
        $mp.Pause(); $paused = $true; Write-Stat
    } elseif ($line -eq "play") {
        $mp.Play(); $paused = $false; Write-Stat
    } elseif ($line -eq "quit") {
        $mp.Stop(); $mp.Close(); break
    }
}
"#;

/// Maps a linear `[0.0, 1.0]` UI slider value to perceptual audio gain (`v^2`)
/// so volume adjustments remain responsive across the full slider range.
pub(crate) fn perceptual_gain(volume: f32) -> f32 {
    let v = volume.clamp(0.0, 1.0);
    v * v
}

fn spawn_audio_process(path: &Path, volume: f32, start_secs: f64) -> std::io::Result<Child> {
    #[cfg(target_os = "macos")]
    {
        let _ = start_secs;
        Command::new("osascript")
            .args(["-l", "JavaScript", "-e", MACOS_JXA_PLAYER])
            .env("TAHU_AUDIO_PATH", path)
            .env("TAHU_AUDIO_VOL", format!("{:.3}", volume.clamp(0.0, 1.0)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
    }
    #[cfg(target_os = "windows")]
    {
        let _ = start_secs;
        Command::new("powershell")
            .args(["-NoProfile", "-Command", WINDOWS_PS_PLAYER])
            .env("TAHU_AUDIO_PATH", path)
            .env("TAHU_AUDIO_VOL", format!("{:.3}", volume.clamp(0.0, 1.0)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = volume;
        Command::new("ffplay")
            .args([
                "-nodisp",
                "-autoexit",
                "-loglevel",
                "quiet",
                "-ss",
                &format!("{:.2}", start_secs.max(0.0)),
            ])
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

/// Lightweight audio player for bundled Tahucchi dialogue voice clips.
/// Runs independently of `MusicPlayer` so poking Tahucchi never restarts background BGM,
/// while supporting live volume updates mid-playback via stdin.
pub struct DialogueVoicePlayer {
    child: Arc<Mutex<Option<(Child, Option<ChildStdin>)>>>,
}

impl DialogueVoicePlayer {
    pub fn new() -> Self {
        Self {
            child: Arc::new(Mutex::new(None)),
        }
    }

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

        let gain = perceptual_gain(volume);
        if let Ok(mut proc_child) = spawn_live_voice_process(&temp_path, gain) {
            let stdin = proc_child.stdin.take();
            if let Ok(mut guard) = self.child.lock() {
                *guard = Some((proc_child, stdin));
            }
        }
    }

    /// Updates volume live on any currently playing Tahucchi voice clip.
    pub fn set_volume(&self, volume: f32) {
        let gain = perceptual_gain(volume);
        if let Ok(mut guard) = self.child.lock() {
            if let Some((ref mut c, ref mut stdin_opt)) = *guard {
                if matches!(c.try_wait(), Ok(None)) {
                    if let Some(ref mut stdin) = stdin_opt {
                        let _ = stdin.write_all(format!("vol {gain:.3}\n").as_bytes());
                        let _ = stdin.flush();
                    }
                }
            }
        }
    }

    pub fn stop(&self) {
        if let Ok(mut guard) = self.child.lock() {
            if let Some((mut c, mut stdin_opt)) = guard.take() {
                if let Some(mut stdin) = stdin_opt.take() {
                    let _ = stdin.write_all(b"quit\n");
                    let _ = stdin.flush();
                }
                let _ = c.kill();
                let _ = c.wait();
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

fn spawn_live_voice_process(path: &Path, gain: f32) -> std::io::Result<Child> {
    let clamped = gain.clamp(0.0, 1.0);
    #[cfg(target_os = "macos")]
    {
        Command::new("osascript")
            .args(["-l", "JavaScript", "-e", MACOS_JXA_PLAYER])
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
            .args(["-NoProfile", "-Command", WINDOWS_PS_PLAYER])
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

/// Plays a short bundled WAV sound effect fire-and-forget at perceptual `volume`
/// without interrupting `MusicPlayer` or `DialogueVoicePlayer`.
pub fn play_sfx_bytes(clip_name: &str, bytes: &[u8], volume: f32) {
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

    let gain = perceptual_gain(volume);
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

    #[test]
    fn parses_stat_lines_and_formats_timestamps() {
        assert_eq!(parse_stat_line("STAT 1 42.500 185.200"), Some((true, 42.5, 185.2)));
        assert_eq!(parse_stat_line("STAT 0 0.000 12.000"), Some((false, 0.0, 12.0)));
        assert_eq!(parse_stat_line("ERR"), None);

        assert_eq!(format_mm_ss(0.0), "0:00");
        assert_eq!(format_mm_ss(65.0), "1:05");
        assert_eq!(format_mm_ss(f64::NAN), "0:00");
    }

    #[test]
    fn perceptual_gain_scales_quadratically_and_clamps() {
        assert_eq!(perceptual_gain(-0.4), 0.0);
        assert_eq!(perceptual_gain(0.0), 0.0);
        assert!((perceptual_gain(0.5) - 0.25).abs() < 1e-6);
        assert_eq!(perceptual_gain(1.0), 1.0);
        assert_eq!(perceptual_gain(1.8), 1.0);
    }
}
