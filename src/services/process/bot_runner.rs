// local python bot process runner and console log buffer

// imports for log models, timestamps, ring buffer, stdio piping, and background threads
use crate::domain::{LogLevel, LogLine};
use chrono::Local;
use std::collections::VecDeque;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

// maximum number of console lines kept in memory
const max_log_line_count: usize = 600;

// manages an optional local bot.py child process and captures its live output
pub struct BotRunner {
    // handle to the running python subprocess (None when stopped)
    child_process: Option<Child>,
    // shared ring buffer filled by stdout and stderr reader threads
    pub logs: Arc<Mutex<VecDeque<LogLine>>>,
}

impl BotRunner {
    // fn new() -> Self
    // └── creates a stopped runner with an empty 600-line log buffer
    pub fn new() -> Self {
        Self {
            child_process: None,
            logs: Arc::new(Mutex::new(VecDeque::with_capacity(max_log_line_count))),
        }
    }

    // fn isRunning(&mut self) -> bool
    // └── checks whether bot.py is still running without blocking the ui thread
    // └── clears child_process and logs the exit status once it stops
    pub fn isRunning(&mut self) -> bool {
        if let Some(child_process) = self.child_process.as_mut() {
            match child_process.try_wait() {
                // process already exited
                Ok(Some(exit_status)) => {
                    self.pushLog(
                        LogLevel::Info,
                        format!("[dashboard] Bot exited ({exit_status})."),
                    );
                    self.child_process = None;
                    false
                }
                // still alive
                Ok(None) => true,
                // status query failed
                Err(_) => false,
            }
        } else {
            false
        }
    }

    // fn is_running(&mut self) -> bool
    // └── compatibility wrapper during incremental refactor
    pub fn is_running(&mut self) -> bool {
        self.isRunning()
    }

    // fn pushLog(&self, level: LogLevel, line_text: String)
    // └── appends a timestamped line to the ring buffer, dropping oldest past max_log_line_count
    pub fn pushLog(&self, level: LogLevel, line_text: String) {
        if let Ok(mut locked_logs) = self.logs.lock() {
            // drop the oldest entry so memory usage stays bounded
            if locked_logs.len() >= max_log_line_count {
                locked_logs.pop_front();
            }

            // push the new timestamped log line
            locked_logs.push_back(LogLine {
                timestamp: Local::now().format("%H:%M:%S").to_string(),
                level,
                text: line_text,
            });
        }
    }

    // fn clearLogs(&self)
    // └── removes all captured console lines
    pub fn clearLogs(&self) {
        if let Ok(mut locked_logs) = self.logs.lock() {
            locked_logs.clear();
        }
    }

    // fn clear_logs(&self)
    // └── compatibility wrapper during incremental refactor
    pub fn clear_logs(&self) {
        self.clearLogs();
    }

    // fn start(&mut self, bot_directory: &str) -> Result<(), String>
    // └── spawns python -u bot.py inside bot_directory and pipes stdout/stderr to reader threads
    // └── forces cloud brain mode and disables ollama for lightweight local preview runs
    pub fn start(&mut self, bot_directory: &str) -> Result<(), String> {
        // do nothing if already running
        if self.isRunning() {
            return Ok(());
        }

        // make sure bot.py actually exists in the chosen folder
        let directory_path = Path::new(bot_directory);
        let script_path = directory_path.join("bot.py");
        if !script_path.is_file() {
            return Err(format!("Could not find bot.py in {}", directory_path.display()));
        }

        // prefer the folder's virtual environment python when available
        let venv_python_path = directory_path.join("venv").join("bin").join("python");
        let python_binary = if venv_python_path.is_file() {
            venv_python_path
        } else {
            Path::new("python3").to_path_buf()
        };

        // build the subprocess command with unbuffered output (-u) for live logs
        let mut command = Command::new(&python_binary);
        command
            .arg("-u")
            .arg("bot.py")
            .current_dir(directory_path)
            .env("BRAIN_MODE", "cloud")
            .env("OLLAMA_ENABLED", "false")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        // spawn the python subprocess
        let mut child_process = command
            .spawn()
            .map_err(|error| format!("Failed to spawn {}: {error}", python_binary.display()))?;

        // record which python executable started the bot
        self.pushLog(
            LogLevel::Info,
            format!("[dashboard] Started bot using {}", python_binary.display()),
        );

        // spin up background reader threads for stdout and stderr
        if let Some(stdout_stream) = child_process.stdout.take() {
            spawnOutputReader(stdout_stream, Arc::clone(&self.logs), false);
        }
        if let Some(stderr_stream) = child_process.stderr.take() {
            spawnOutputReader(stderr_stream, Arc::clone(&self.logs), true);
        }

        // keep the child handle so stop() can shut it down later
        self.child_process = Some(child_process);
        Ok(())
    }

    // fn stop(&mut self)
    // └── terminates bot.py and waits for cleanup
    pub fn stop(&mut self) {
        if let Some(mut child_process) = self.child_process.take() {
            let _ = child_process.kill();
            let _ = child_process.wait();
            self.pushLog(LogLevel::Info, "[dashboard] Bot stopped.".to_string());
        }
    }
}

impl Drop for BotRunner {
    // fn drop(&mut self)
    // └── stops any lingering bot.py subprocess when the dashboard closes
    fn drop(&mut self) {
        self.stop();
    }
}

// background stream reader

// fn spawnOutputReader(stream, shared_logs, is_stderr)
// └── reads lines on a background thread and classifies each line by log level
fn spawnOutputReader<R: std::io::Read + Send + 'static>(
    stream: R,
    shared_logs: Arc<Mutex<VecDeque<LogLine>>>,
    is_stderr: bool,
) {
    thread::spawn(move || {
        let reader = BufReader::new(stream);

        // keep pulling lines until the child process closes the pipe
        for line_text in reader.lines().map_while(Result::ok) {
            let lowercase_line = line_text.to_ascii_lowercase();

            // color-code errors, voice messages, and minecraft bridge logs
            let level = if is_stderr
                && (lowercase_line.contains("error")
                    || lowercase_line.contains("traceback")
                    || lowercase_line.contains("exception"))
                || lowercase_line.contains("[groq] error")
                || lowercase_line.contains("error:")
            {
                LogLevel::Error
            } else if lowercase_line.contains("[voice") || lowercase_line.contains("[listen") {
                LogLevel::Voice
            } else if lowercase_line.contains("[mc-bridge") || lowercase_line.contains("minecraft") {
                LogLevel::Mc
            } else {
                LogLevel::Info
            };

            // lock the shared buffer briefly to push the line
            if let Ok(mut locked_logs) = shared_logs.lock() {
                if locked_logs.len() >= max_log_line_count {
                    locked_logs.pop_front();
                }

                locked_logs.push_back(LogLine {
                    timestamp: Local::now().format("%H:%M:%S").to_string(),
                    level,
                    text: line_text,
                });
            }
        }
    });
}
