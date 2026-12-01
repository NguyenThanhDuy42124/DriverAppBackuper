use chrono::Local;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub type LogSink = Box<dyn Fn(&str, &str, &str) + Send + Sync>;
pub type ProgressSink = Box<dyn Fn(&str, u8, &str) + Send + Sync>;

pub struct AppLogger {
    log_path: PathBuf,
    file_lock: Mutex<()>,
    log_sink: Mutex<Option<LogSink>>,
    progress_sink: Mutex<Option<ProgressSink>>,
}

impl AppLogger {
    pub fn new(log_path: PathBuf) -> Self {
        if let Some(parent) = log_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        Self {
            log_path,
            file_lock: Mutex::new(()),
            log_sink: Mutex::new(None),
            progress_sink: Mutex::new(None),
        }
    }

    pub fn default_log_path() -> PathBuf {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("TEMP").map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("FastRestore").join("fastrestore.log")
    }

    pub fn log_path(&self) -> &Path {
        &self.log_path
    }

    pub fn set_sinks(&self, log_sink: LogSink, progress_sink: ProgressSink) {
        if let Ok(mut g) = self.log_sink.lock() {
            *g = Some(log_sink);
        }
        if let Ok(mut g) = self.progress_sink.lock() {
            *g = Some(progress_sink);
        }
    }

    pub fn info(&self, message: impl AsRef<str>) {
        self.write_line("INFO", message.as_ref());
    }

    pub fn warn(&self, message: impl AsRef<str>) {
        self.write_line("WARN", message.as_ref());
    }

    pub fn error(&self, message: impl AsRef<str>) {
        self.write_line("ERROR", message.as_ref());
    }

    pub fn progress(&self, task: &str, percent: u8, message: impl AsRef<str>) {
        let msg = message.as_ref();
        let clamped = percent.min(100);
        self.write_line("INFO", &format!("[{task} {clamped}%] {msg}"));
        if let Ok(guard) = self.progress_sink.lock() {
            if let Some(cb) = guard.as_ref() {
                cb(task, clamped, msg);
            }
        }
    }

    fn write_line(&self, level: &str, message: &str) {
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        if let Ok(_guard) = self.file_lock.lock() {
            if let Some(parent) = self.log_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Ok(mut file) = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.log_path)
            {
                let _ = writeln!(file, "{timestamp} [{level}] {message}");
            }
        }
        if let Ok(guard) = self.log_sink.lock() {
            if let Some(cb) = guard.as_ref() {
                cb(&timestamp, level, message);
            }
        }
    }

    pub fn read_recent_lines(&self, limit: usize) -> Vec<String> {
        let content = fs::read_to_string(&self.log_path).unwrap_or_default();
        let mut lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();
        if lines.len() > limit {
            lines.drain(0..lines.len() - limit);
        }
        lines
    }
}
