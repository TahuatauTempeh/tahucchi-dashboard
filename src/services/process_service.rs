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

pub struct BotRunner {
    child: Option<Child>,
    pub logs: Arc<Mutex<VecDeque<LogLine>>>,
}

impl BotRunner {
    pub fn new() -> Self {
        Self {
            child: None,
            logs: Arc::new(Mutex::new(VecDeque::with_capacity(600))),
        }
    }

    pub fn is_running(&mut self) -> bool {
        if let Some(child) = self.child.as_mut() {
            match child.try_wait() {
                Ok(Some(status)) => {
                    self.push_log(
                        LogLevel::Info,
                        format!("[dashboard] Bot exited ({status})."),
                    );
                    self.child = None;
                    false
                }
                Ok(None) => true,
                Err(_) => false,
            }
        } else {
            false
        }
    }

    pub fn push_log(&self, level: LogLevel, text: String) {
        if let Ok(mut guard) = self.logs.lock() {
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

    pub fn clear_logs(&self) {
        if let Ok(mut guard) = self.logs.lock() {
            guard.clear();
        }
    }

    pub fn start(&mut self, tahucchi_dir: &str) -> Result<(), String> {
        if self.is_running() {
            return Ok(());
        }
        let dir = Path::new(tahucchi_dir);
        let bot_py = dir.join("bot.py");
        if !bot_py.is_file() {
            return Err(format!("Could not find bot.py in {}", dir.display()));
        }

        let venv_python = dir.join("venv").join("bin").join("python");
        let python_bin = if venv_python.is_file() {
            venv_python
        } else {
            Path::new("python3").to_path_buf()
        };

        let mut cmd = Command::new(&python_bin);
        cmd.arg("-u")
            .arg("bot.py")
            .current_dir(dir)
            .env("BRAIN_MODE", "cloud")
            .env("OLLAMA_ENABLED", "false")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Failed to spawn {}: {e}", python_bin.display()))?;

        self.push_log(
            LogLevel::Info,
            format!("[dashboard] Started bot using {}", python_bin.display()),
        );

        if let Some(stdout) = child.stdout.take() {
            spawn_reader(stdout, Arc::clone(&self.logs), false);
        }
        if let Some(stderr) = child.stderr.take() {
            spawn_reader(stderr, Arc::clone(&self.logs), true);
        }

        self.child = Some(child);
        Ok(())
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
            self.push_log(LogLevel::Info, "[dashboard] Bot stopped.".to_string());
        }
    }
}

impl Drop for BotRunner {
    fn drop(&mut self) {
        self.stop();
    }
}

fn spawn_reader<R: std::io::Read + Send + 'static>(
    stream: R,
    logs: Arc<Mutex<VecDeque<LogLine>>>,
    is_stderr: bool,
) {
    thread::spawn(move || {
        let reader = BufReader::new(stream);
        for line in reader.lines().map_while(Result::ok) {
            let lower = line.to_ascii_lowercase();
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
