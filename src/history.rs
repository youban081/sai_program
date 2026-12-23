use crate::config::default_config_path;
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// A single recorded cleanup or recovery event saved in JSONL format.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActionLogEntry {
    pub timestamp_unix_secs: u64,
    pub action: String,
    pub detail: String,
}

impl ActionLogEntry {
    pub fn new(action: impl Into<String>, detail: impl Into<String>) -> Self {
        let timestamp_unix_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        Self {
            timestamp_unix_secs,
            action: action.into(),
            detail: detail.into(),
        }
    }
}

pub fn default_history_path() -> Option<PathBuf> {
    let cfg = default_config_path()?;
    let parent = cfg.parent()?;
    Some(parent.join("history.jsonl"))
}

/// Appends one JSONL log entry to `path`, creating parent directories if needed.
pub fn append_log(path: &Path, entry: &ActionLogEntry) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let line = serde_json::to_string(entry).map_err(io::Error::other)?;
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(file, "{line}")?;
    Ok(())
}

/// Reads up to `limit` most recent log entries (newest first).
pub fn read_recent_logs(path: &Path, limit: usize) -> io::Result<Vec<ActionLogEntry>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = fs::read_to_string(path)?;
    let mut entries: Vec<ActionLogEntry> = content
        .lines()
        .filter_map(|line| serde_json::from_str::<ActionLogEntry>(line).ok())
        .collect();
    entries.reverse();
    entries.truncate(limit);
    Ok(entries)
}
