// --- FILE PURPOSE ---
// Local bot.py process runner and live log ring buffer.
// Starts/stops the Python bot from the configured bot folder and captures stdout/stderr lines
// on background threads so the Overview Local Console streams logs smoothly.

use crate::domain::{LogLevel, LogLine};
use chrono::Local;
use std::collections::VecDeque;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

/* ---------- BOT RUNNER STRUCT ---------- */

// manages the optional local python bot.py subprocess and stores up to 600 recent log lines
pub struct BotRunner {
    // active child process (None if the local bot isn't running)
    child: Option<Child>,
    // shared ring buffer filled by stdout/stderr reader threads
    pub logs: Arc<Mutex<VecDeque<LogLine>>>,
}

impl BotRunner {
    // new() -> Self
    // └── creates a stopped runner with an empty 600-line log buffer
    pub fn new() -> Self {
        Self {
            child: None,
            logs: Arc::new(Mutex::new(VecDeque::with_capacity(600))),
        }
    }

    // is_running(&mut self) -> bool
    // └── checks if bot.py is still alive without blocking the ui
    // └── clears self.child and logs the exit code once it stops
    pub fn is_running(&mut self) -> bool {
        if let Some(child) = self.child.as_mut() {
            match child.try_wait() {
                // process already exited
                Ok(Some(status)) => {
                    self.push_log(
                        LogLevel::Info,
                        format!("[dashboard] Bot exited ({status})."),
                    );
                    self.child = None;
                    false
                }
                // still running normally
                Ok(None) => true,
                // couldn't query status
                Err(_) => false,
            }
        } else {
            false
        }
    }

    // push_log(&self, level, text)
    // └── appends one timestamped line to the buffer (drops oldest if over 600)
    pub fn push_log(&self, level: LogLevel, text: String) {
        if let Ok(mut guard) = self.logs.lock() {
            // keep memory capped at 600 lines
            if guard.len() >= 600 {
                guard.pop_front();
            }
            guard.push_back(LogLine {
                timestamp: Local::now().format("%H:%M:%S").to_string(),
                level,
                text,
            });
        }
    }

    // clear_logs(&self)
    // └── wipes all saved console lines
    pub fn clear_logs(&self) {
        if let Ok(mut guard) = self.logs.lock() {
            guard.clear();
        }
    }

    // start(&mut self, tahucchi_dir) -> Result<(), String>
    // └── spawns python -u bot.py inside the configured folder and pipes stdout/stderr
    // └── careful: forces BRAIN_MODE=cloud and OLLAMA_ENABLED=false for quick local testing
    pub fn start(&mut self, tahucchi_dir: &str) -> Result<(), String> {
        // don't spawn a second copy if it's already running
        if self.is_running() {
            return Ok(());
        }
        // verify bot.py actually exists in the chosen folder
        let dir = Path::new(tahucchi_dir);
        let bot_py = dir.join("bot.py");
        if !bot_py.is_file() {
            return Err(format!("Could not find bot.py in {}", dir.display()));
        }

        // prefer the folder's venv python if present, otherwise use system python3
        let venv_python = dir.join("venv").join("bin").join("python");
        let python_bin = if venv_python.is_file() {
            venv_python
        } else {
            Path::new("python3").to_path_buf()
        };

        // build the subprocess command with unbuffered output (-u) so logs appear live
        let mut cmd = Command::new(&python_bin);
        cmd.arg("-u")
            .arg("bot.py")
            .current_dir(dir)
            .env("BRAIN_MODE", "cloud")
            .env("OLLAMA_ENABLED", "false")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        // launch the python process
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Failed to spawn {}: {e}", python_bin.display()))?;

        // record which python executable we used
        self.push_log(
            LogLevel::Info,
            format!("[dashboard] Started bot using {}", python_bin.display()),
        );

        // spin up background threads to read stdout and stderr line by line
        if let Some(stdout) = child.stdout.take() {
            spawn_reader(stdout, Arc::clone(&self.logs), false);
        }
        if let Some(stderr) = child.stderr.take() {
            spawn_reader(stderr, Arc::clone(&self.logs), true);
        }

        // save the child handle so we can stop it later
        self.child = Some(child);
        Ok(())
    }

    // stop(&mut self)
    // └── forcefully stops bot.py and waits for it to exit cleanly
    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
            self.push_log(LogLevel::Info, "[dashboard] Bot stopped.".to_string());
        }
    }
}

/* ---------- CLEANUP ON EXIT ---------- */

impl Drop for BotRunner {
    // make sure we don't leave a stray bot.py running when the dashboard closes
    fn drop(&mut self) {
        self.stop();
    }
}

/* ---------- LOG READER THREAD ---------- */

// spawn_reader(stream, logs, is_stderr)
// └── reads lines from stdout or stderr on a background thread and tags each line by type
fn spawn_reader<R: std::io::Read + Send + 'static>(
    stream: R,
    logs: Arc<Mutex<VecDeque<LogLine>>>,
    is_stderr: bool,
) {
    thread::spawn(move || {
        let reader = BufReader::new(stream);
        // keep pulling lines until the pipe closes
        for line in reader.lines().map_while(Result::ok) {
            let lower = line.to_ascii_lowercase();
            // classify the line so the console can color-code errors, voice, and mc bridge logs
            let level = if is_stderr
                && (lower.contains("error") || lower.contains("traceback") || lower.contains("exception"))
                || lower.contains("[groq] error")
                || lower.contains("error:")
            {
                LogLevel::Error
            } else if lower.contains("[voice") || lower.contains("[listen") {
                LogLevel::Voice
            } else if lower.contains("[mc-bridge") || lower.contains("minecraft") {
                LogLevel::Mc
            } else {
                LogLevel::Info
            };
            // lock the shared buffer briefly to push the new line
            if let Ok(mut guard) = logs.lock() {
                if guard.len() >= 600 {
                    guard.pop_front();
                }
                guard.push_back(LogLine {
                    timestamp: Local::now().format("%H:%M:%S").to_string(),
                    level,
                    text: line,
                });
            }
        }
    });
}
