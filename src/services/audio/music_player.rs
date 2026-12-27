// persistent background music player using native platform backends

use crate::services::audio::audio_files::{
    findMusicDir, formatTrackDisplayName, perceptualGain, scanMusicDir,
};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

// platform jxa script for live volume/seek playback on macos
#[cfg(target_os = "macos")]
pub(crate) const macos_jxa_player: &str = r#"
ObjC.import("AVFoundation");
ObjC.import("Foundation");
ObjC.import("stdlib");
var env = $.NSProcessInfo.processInfo.environment;
var path = env.objectForKey("TAHU_AUDIO_PATH").js;
var vol = parseFloat(env.objectForKey("TAHU_AUDIO_VOL").js || "0.5");
var url = $.NSURL.fileURLWithPath(path);
var fm = $.NSFileManager.defaultManager;
function openAudioPlayer(pth) {
    var srcUrl = $.NSURL.fileURLWithPath(pth);
    var err = Ref();
    var p = $.AVAudioPlayer.alloc.initWithContentsOfURLError(srcUrl, err);
    if (p && !p.isNil() && p.prepareToPlay) return p;
    var attrs = fm.attributesOfItemAtPathError(pth, null);
    var fsize = (attrs && !attrs.isNil() && attrs.objectForKey($.NSFileSize)) ? attrs.objectForKey($.NSFileSize).longLongValue : 0;
    var base = pth.split("/").pop().replace(/[^a-zA-Z0-9._-]/g, "_");
    var cafPath = $.NSTemporaryDirectory().js + "tahu_caf_" + base + "_" + fsize + ".caf";
    if (!fm.fileExistsAtPath(cafPath)) {
        var af = $.AVAudioFile.alloc.initForReadingError(srcUrl, err);
        if (!af || af.isNil()) return null;
        var fmt = af.processingFormat;
        var buf = $.AVAudioPCMBuffer.alloc.initWithPCMFormatFrameCapacity(fmt, af.length);
        if (!af.readIntoBufferError(buf, err)) return null;
        var cafUrl = $.NSURL.fileURLWithPath(cafPath);
        var out = $.AVAudioFile.alloc.initForWritingSettingsError(cafUrl, fmt.settings, err);
        if (!out || out.isNil()) return null;
        if (!out.writeFromBufferError(buf, err)) return null;
    }
    var p2 = $.AVAudioPlayer.alloc.initWithContentsOfURLError($.NSURL.fileURLWithPath(cafPath), err);
    if (p2 && !p2.isNil() && p2.prepareToPlay) return p2;
    return null;
}
var player = openAudioPlayer(path);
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

// platform powershell script for live volume/seek playback on windows
#[cfg(target_os = "windows")]
pub(crate) const windows_ps_player: &str = r#"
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

// fn parseStatLine(line: &str)
// └── parses a "STAT playing pos dur" line emitted by the native audio helper
pub(crate) fn parseStatLine(line: &str) -> Option<(bool, f64, f64)> {
    let mut parts = line.split_whitespace();
    if parts.next()? != "STAT" {
        return None;
    }

    let is_playing = parts.next()? == "1";
    let position: f64 = parts.next()?.parse().ok()?;
    let duration: f64 = parts.next()?.parse().ok()?;

    Some((
        is_playing,
        if position.is_finite() { position.max(0.0) } else { 0.0 },
        if duration.is_finite() { duration.max(0.0) } else { 0.0 },
    ))
}

// fn supportsLiveStdin()
// └── returns true on platforms whose backend accepts live stdin commands
const fn supportsLiveStdin() -> bool {
    cfg!(any(target_os = "macos", target_os = "windows"))
}

// shared playback telemetry updated by the stdout reader thread
#[derive(Default, Clone, Copy)]
struct PlaybackMetrics {
    position: f64,
    duration: f64,
    backend_playing: bool,
    has_started: bool,
}

// persistent background music player keeping track of playlist and backend process
pub struct MusicPlayer {
    pub custom_dir: String,
    pub music_dir: Option<PathBuf>,
    pub tracks: Vec<PathBuf>,
    pub current_index: usize,
    pub playing: bool,
    pub paused: bool,
    pub shuffle: bool,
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
    // fn new(volume: f32, custom_dir: String)
    // └── creates a music player and scans the active music folder immediately
    pub fn new(volume: f32, custom_dir: String) -> Self {
        let mut player = Self {
            custom_dir,
            music_dir: None,
            tracks: Vec::new(),
            current_index: 0,
            playing: false,
            paused: false,
            shuffle: false,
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

    // fn set_custom_dir(&mut self, dir: String)
    // └── switches the music source folder, stopping current playback first
    pub fn set_custom_dir(&mut self, dir: String) {
        self.stop();
        self.custom_dir = dir;
        self.rescan();
    }

    // fn rescan(&mut self)
    // └── refreshes the playlist from the custom folder or bundled assets/music
    pub fn rescan(&mut self) {
        let trimmed = self.custom_dir.trim();
        let active_dir = if !trimmed.is_empty() && Path::new(trimmed).is_dir() {
            Some(PathBuf::from(trimmed))
        } else {
            findMusicDir()
        };

        self.tracks = active_dir
            .as_deref()
            .map(scanMusicDir)
            .unwrap_or_default();
        self.music_dir = active_dir;

        // wrap index back to start if the playlist shrank
        if self.current_index >= self.tracks.len() {
            self.current_index = 0;
        }
    }

    // fn set_shuffle(&mut self, enabled: bool)
    // └── turns random next-track selection on or off
    pub fn set_shuffle(&mut self, enabled: bool) {
        self.shuffle = enabled;
    }

    // fn pickNextIndex(&self) -> usize
    // └── picks either the sequential next track or a different random track when shuffle is on
    pub(crate) fn pickNextIndex(&self) -> usize {
        if self.tracks.is_empty() {
            return 0;
        }
        if !self.shuffle || self.tracks.len() == 1 {
            return (self.current_index + 1) % self.tracks.len();
        }

        // mix wall-clock nanos with current index to pick a varied next track
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.subsec_nanos() as usize)
            .unwrap_or(0);
        let mixed = nanos ^ self.current_index.wrapping_mul(2654435761);
        let candidate = mixed % (self.tracks.len() - 1);

        // shift past current_index so shuffle never repeats the same song back to back
        if candidate >= self.current_index {
            candidate + 1
        } else {
            candidate
        }
    }

    // fn current_track_name(&self)
    // └── returns a clean display title for the active track or an empty state message
    pub fn current_track_name(&self) -> String {
        self.tracks
            .get(self.current_index)
            .and_then(|path| path.file_name())
            .and_then(|name| name.to_str())
            .map(formatTrackDisplayName)
            .unwrap_or_else(|| "No audio files in selected folder".to_string())
    }

    // fn toggle_play(&mut self)
    // └── toggles between playing, paused, and starting the current track
    pub fn toggle_play(&mut self) {
        if self.child.is_some() && self.playing {
            if self.paused {
                if self.sendCommand("play") {
                    self.paused = false;
                    self.fallback_started_at = Instant::now();
                } else {
                    self.playFrom(self.position_secs);
                }
            } else if self.sendCommand("pause") {
                self.paused = true;
                self.fallback_offset_secs = self.position_secs;
            } else {
                self.stop();
            }
        } else if self.paused && !self.tracks.is_empty() {
            let resume_at = self.position_secs;
            self.playFrom(resume_at);
        } else {
            self.play_current();
        }
    }

    // fn next_track(&mut self)
    // └── advances to the next track, restarting playback if already playing
    pub fn next_track(&mut self) {
        if self.tracks.is_empty() {
            return;
        }

        self.current_index = self.pickNextIndex();
        if self.playing {
            self.play_current();
        } else {
            self.position_secs = 0.0;
            self.duration_secs = 0.0;
            self.paused = false;
        }
    }

    // fn prev_track(&mut self)
    // └── moves to the previous track, wrapping from the start to the end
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

    // fn set_volume(&mut self, volume: f32)
    // └── updates playback volume live on the active backend without restarting
    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        if self.child.is_some() {
            let gain = perceptualGain(self.volume);
            let _ = self.sendCommand(&format!("vol {gain:.3}"));
        }
    }

    // fn seek(&mut self, secs: f64)
    // └── jumps playback to the requested second offset in the active track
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
            if !self.sendCommand(&format!("seek {clamped:.3}")) {
                self.playFrom(clamped);
            }
        } else if !self.tracks.is_empty() {
            self.playFrom(clamped);
        }
    }

    // fn play_current(&mut self)
    // └── starts the currently selected track from the beginning
    pub fn play_current(&mut self) {
        self.playFrom(0.0);
    }

    // fn playFrom(&mut self, start_secs: f64)
    // └── spawns the native backend process starting at start_secs
    fn playFrom(&mut self, start_secs: f64) {
        self.stopChildOnly();

        let Some(track) = self.tracks.get(self.current_index).cloned() else {
            self.playing = false;
            self.paused = false;
            self.position_secs = 0.0;
            self.duration_secs = 0.0;
            return;
        };

        // reset shared playback telemetry before spawning the helper
        if let Ok(mut guard) = self.metrics.lock() {
            *guard = PlaybackMetrics {
                position: start_secs.max(0.0),
                duration: 0.0,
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
            spawnAudioProcess(&track, perceptualGain(self.volume), start_secs.max(0.0))
        {
            self.child_stdin = child.stdin.take();

            // read status lines emitted by the helper on a background thread
            if let Some(stdout) = child.stdout.take() {
                let metrics_ref = Arc::clone(&self.metrics);
                thread::spawn(move || {
                    let reader = BufReader::new(stdout);
                    for line in reader.lines().map_while(Result::ok) {
                        if let Some((is_playing, position, duration)) = parseStatLine(&line) {
                            if let Ok(mut guard) = metrics_ref.lock() {
                                guard.position = position;
                                guard.duration = duration;
                                guard.backend_playing = is_playing;
                                if is_playing {
                                    guard.has_started = true;
                                }
                            }
                        }
                    }
                });
            }

            if start_secs > 0.05 && supportsLiveStdin() {
                let _ = self.sendCommand(&format!("seek {:.3}", start_secs.max(0.0)));
            }

            self.child = Some(child);
            self.playing = true;
        } else {
            self.playing = false;
        }
    }

    // fn stop(&mut self)
    // └── stops playback and resets timing counters
    pub fn stop(&mut self) {
        self.playing = false;
        self.paused = false;
        self.position_secs = 0.0;
        self.duration_secs = 0.0;
        self.stopChildOnly();
    }

    // fn stopChildOnly(&mut self)
    // └── asks the backend process to quit and reaps it
    fn stopChildOnly(&mut self) {
        if let Some(mut stdin) = self.child_stdin.take() {
            let _ = stdin.write_all(b"quit\n");
            let _ = stdin.flush();
        }
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    // fn sendCommand(&mut self, command: &str)
    // └── writes a single newline-delimited command to the live backend stdin
    fn sendCommand(&mut self, command: &str) -> bool {
        if !supportsLiveStdin() {
            return false;
        }
        if let Some(stdin) = self.child_stdin.as_mut() {
            if stdin.write_all(format!("{command}\n").as_bytes()).is_ok() && stdin.flush().is_ok() {
                return true;
            }
        }
        false
    }

    // fn poll(&mut self)
    // └── polls playback position and auto-advances when a track ends
    pub fn poll(&mut self) {
        if !self.playing {
            return;
        }

        // poll every 250ms so seek bars stay smooth without spamming stdin
        if !self.paused && self.last_stat_poll.elapsed() >= Duration::from_millis(250) {
            self.last_stat_poll = Instant::now();
            if supportsLiveStdin() {
                let _ = self.sendCommand("stat");
            } else {
                self.position_secs =
                    self.fallback_offset_secs + self.fallback_started_at.elapsed().as_secs_f64();
            }
        }

        let mut natural_end = false;
        if supportsLiveStdin() {
            if let Ok(guard) = self.metrics.lock() {
                if guard.duration > 0.0 {
                    self.duration_secs = guard.duration;
                }
                if guard.has_started {
                    self.position_secs = guard.position;
                }
                if !self.paused && guard.has_started && !guard.backend_playing {
                    natural_end = true;
                }
            }
        }

        let child_exited = match self.child.as_mut() {
            Some(child) => matches!(child.try_wait(), Ok(Some(_)) | Err(_)),
            None => true,
        };

        // advance to the next track when the current one finishes
        if child_exited || natural_end {
            self.stopChildOnly();
            if self.tracks.is_empty() {
                self.playing = false;
                self.paused = false;
            } else {
                self.current_index = self.pickNextIndex();
                self.play_current();
            }
        }
    }
}

impl Drop for MusicPlayer {
    // fn drop(&mut self)
    // └── guarantees the background audio helper terminates when dropped
    fn drop(&mut self) {
        self.stop();
    }
}

// fn spawnAudioProcess(path: &Path, volume: f32, start_secs: f64)
// └── spawns the platform-specific backend process for background music playback
fn spawnAudioProcess(path: &Path, volume: f32, start_secs: f64) -> std::io::Result<Child> {
    #[cfg(target_os = "macos")]
    {
        let _ = start_secs;
        Command::new("osascript")
            .args(["-l", "JavaScript", "-e", macos_jxa_player])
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
            .args(["-NoProfile", "-Command", windows_ps_player])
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
