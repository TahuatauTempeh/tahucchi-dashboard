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
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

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

        let temp_path = std::env::temp_dir().join(format!("tahu_voice_{clip_idx}.ogg"));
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

// persistent macos sfx daemon so ogg opus clips play natively with low latency
#[cfg(target_os = "macos")]
fn macosSfxDaemon() -> &'static Mutex<Option<(Child, ChildStdin)>> {
    static daemon: OnceLock<Mutex<Option<(Child, ChildStdin)>>> = OnceLock::new();
    daemon.get_or_init(|| Mutex::new(None))
}

#[cfg(target_os = "macos")]
fn playSfxViaMacosDaemon(path: &Path, gain: f32) {
    let script = r#"
ObjC.import("AVFoundation");
ObjC.import("Foundation");
var stdin = $.NSFileHandle.fileHandleWithStandardInput;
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
var pool = [];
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
        var sp1 = line.indexOf(" ");
        var sp2 = line.indexOf(" ", sp1 + 1);
        if (sp1 < 0 || sp2 < 0) continue;
        var cmd = line.slice(0, sp1);
        if (cmd !== "play") continue;
        var vol = parseFloat(line.slice(sp1 + 1, sp2));
        var pth = line.slice(sp2 + 1);
        var player = openAudioPlayer(pth);
        if (player && !player.isNil()) {
            player.volume = Math.max(0, Math.min(1, isNaN(vol) ? 0.5 : vol));
            player.play;
            pool.push(player);
            if (pool.length > 8) pool.shift();
        }
    }
}
"#;
    let Ok(mut guard) = macosSfxDaemon().lock() else {
        return;
    };
    let alive = match guard.as_mut() {
        Some((child, _)) => matches!(child.try_wait(), Ok(None)),
        None => false,
    };
    if !alive {
        if let Ok(mut child) = Command::new("osascript")
            .args(["-l", "JavaScript", "-e", script])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(stdin) = child.stdin.take() {
                *guard = Some((child, stdin));
            }
        }
    }
    if let Some((_, stdin)) = guard.as_mut() {
        let msg = format!("play {:.3} {}\n", gain.clamp(0.0, 1.0), path.display());
        let _ = stdin.write_all(msg.as_bytes());
        let _ = stdin.flush();
    }
}

// fn playSfxBytes(clip_name: &str, bytes: &[u8], volume: f32)
// └── plays a short bundled ogg sound effect without interrupting music or voice
pub fn playSfxBytes(clip_name: &str, bytes: &[u8], volume: f32) {
    if bytes.is_empty() || volume <= 0.001 {
        return;
    }

    let temp_path = std::env::temp_dir().join(format!("tahu_sfx_{clip_name}.ogg"));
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
        playSfxViaMacosDaemon(&temp_path, gain);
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

// looping background music player dedicated to the startup loading screen
pub struct LoadingAudioPlayer {
    child: Arc<Mutex<Option<(Child, Option<ChildStdin>)>>>,
}

impl LoadingAudioPlayer {
    // fn new()
    // └── creates an idle loading loop audio player
    pub fn new() -> Self {
        Self {
            child: Arc::new(Mutex::new(None)),
        }
    }

    // fn start(&self, bytes: &[u8], volume: f32)
    // └── caches the loading loop in temp storage and plays it continuously with live volume
    pub fn start(&self, bytes: &[u8], volume: f32) {
        if bytes.is_empty() {
            return;
        }
        self.stop();

        let temp_path = std::env::temp_dir().join("tahu_loading_loop.ogg");
        let needs_write = match fs::metadata(&temp_path) {
            Ok(meta) => meta.len() != bytes.len() as u64,
            Err(_) => true,
        };
        if needs_write && fs::write(&temp_path, bytes).is_err() {
            return;
        }

        let gain = perceptualGain(volume);
        if let Ok(mut process_child) = spawnLoopingAudioProcess(&temp_path, gain) {
            let stdin = process_child.stdin.take();
            if let Ok(mut guard) = self.child.lock() {
                *guard = Some((process_child, stdin));
            }
        }
    }

    // fn set_volume(&self, volume: f32)
    // └── updates looping loading music volume live without restarting playback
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

    // fn fade_out_and_stop(&self)
    // └── smoothly fades out the loading loop on a helper thread so playback never cuts abruptly
    pub fn fade_out_and_stop(&self) {
        let taken = self.child.lock().ok().and_then(|mut guard| guard.take());
        if let Some((mut child, mut stdin_opt)) = taken {
            std::thread::spawn(move || {
                if let Some(mut stdin) = stdin_opt.take() {
                    let _ = stdin.write_all(b"fadeout\n");
                    let _ = stdin.flush();
                }
                for _ in 0..16 {
                    if matches!(child.try_wait(), Ok(Some(_)) | Err(_)) {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
                let _ = child.kill();
                let _ = child.wait();
            });
        }
    }

    // fn stop(&self)
    // └── cleanly terminates the looping loading audio process if running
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

impl Default for LoadingAudioPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for LoadingAudioPlayer {
    fn drop(&mut self) {
        self.stop();
    }
}

// fn spawnLoopingAudioProcess(path: &Path, gain: f32)
// └── spawns a native looping player accepting live vol/quit stdin commands
fn spawnLoopingAudioProcess(path: &Path, gain: f32) -> std::io::Result<Child> {
    let clamped = gain.clamp(0.0, 1.0);
    #[cfg(target_os = "macos")]
    {
        let script = r#"
ObjC.import("AVFoundation");
ObjC.import("Foundation");
ObjC.import("stdlib");
var env = $.NSProcessInfo.processInfo.environment;
var path = env.objectForKey("TAHU_AUDIO_PATH").js;
var vol = parseFloat(env.objectForKey("TAHU_AUDIO_VOL").js || "0.5");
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
var stdin = $.NSFileHandle.fileHandleWithStandardInput;
if (!player || player.isNil()) { $.exit(1); }
player.numberOfLoops = -1;
player.volume = Math.max(0, Math.min(1, isNaN(vol) ? 0.5 : vol));
player.play;
var buf = "";
while (true) {
    var data = stdin.availableData;
    if (data.length === 0) break;
    buf += $.NSString.alloc.initWithDataEncoding(data, $.NSUTF8StringEncoding).js;
    var lines = buf.split("\n");
    buf = lines.pop();
    for (var i = 0; i < lines.length; i++) {
        var line = lines[i].trim();
        if (line.indexOf("vol ") === 0) {
            var v = parseFloat(line.slice(4));
            if (!isNaN(v)) player.setVolume(Math.max(0, Math.min(1, v)));
        } else if (line === "fadeout") {
            var startVol = player.volume;
            var steps = 28;
            for (var s = steps - 1; s >= 0; s--) {
                player.setVolume(startVol * (s / steps));
                $.NSThread.sleepForTimeInterval(0.032);
            }
            player.stop;
            $.exit(0);
        } else if (line === "quit") {
            player.stop;
            $.exit(0);
        }
    }
}
"#;
        Command::new("osascript")
            .args(["-l", "JavaScript", "-e", script])
            .env("TAHU_AUDIO_PATH", path)
            .env("TAHU_AUDIO_VOL", format!("{clamped:.3}"))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    }
    #[cfg(target_os = "windows")]
    {
        let script = r#"
Add-Type -AssemblyName PresentationCore
$mp = New-Object System.Windows.Media.MediaPlayer
$mp.Open([Uri]$env:TAHU_AUDIO_PATH)
$vol = 0.5
[double]::TryParse($env:TAHU_AUDIO_VOL, [ref]$vol) | Out-Null
$mp.Volume = [Math]::Max(0.0, [Math]::Min(1.0, $vol))
$mp.Add_MediaEnded({ $mp.Position = [TimeSpan]::Zero; $mp.Play() })
$mp.Play()
while ($true) {
    $line = [Console]::In.ReadLine()
    if ($null -eq $line) { break }
    $line = $line.Trim()
    if ($line.StartsWith("vol ")) {
        $v = 0.5
        if ([double]::TryParse($line.Substring(4), [ref]$v)) {
            $mp.Volume = [Math]::Max(0.0, [Math]::Min(1.0, $v))
        }
    } elseif ($line -eq "fadeout") {
        $startVol = $mp.Volume
        for ($s = 27; $s -ge 0; $s--) {
            $mp.Volume = $startVol * ($s / 28.0)
            Start-Sleep -Milliseconds 32
        }
        $mp.Stop(); $mp.Close(); break
    } elseif ($line -eq "quit") {
        $mp.Stop(); $mp.Close(); break
    }
}
"#;
        Command::new("powershell")
            .args(["-NoProfile", "-Command", script])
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
            .args(["-nodisp", "-loop", "0", "-loglevel", "quiet"])
            .arg(path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    }
}
