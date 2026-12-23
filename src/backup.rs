use crate::config::default_config_path;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Type of system state preserved in a backup snapshot.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum BackupKind {
    WindowsRunEntry {
        key_path: String,
        value_name: String,
        value_data: Option<String>,
    },
    LinuxDesktopEntry {
        file_path: PathBuf,
        original_content: String,
    },
}

/// Serialized rollback snapshot written before mutating startup/registry settings.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BackupSnapshot {
    pub id: String,
    pub created_unix_secs: u64,
    pub description: String,
    pub kind: BackupKind,
}

impl BackupSnapshot {
    pub fn new(description: impl Into<String>, kind: BackupKind) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        Self {
            id: format!("bk_{}_{}", now.as_secs(), now.subsec_nanos()),
            created_unix_secs: now.as_secs(),
            description: description.into(),
            kind,
        }
    }
}

#[derive(Debug)]
pub enum BackupError {
    Io(io::Error),
    Json(serde_json::Error),
}

impl std::fmt::Display for BackupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BackupError::Io(err) => write!(f, "backup I/O error: {err}"),
            BackupError::Json(err) => write!(f, "backup JSON error: {err}"),
        }
    }
}

impl std::error::Error for BackupError {}

impl From<io::Error> for BackupError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<serde_json::Error> for BackupError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

/// Directory-backed store for JSON rollback snapshots.
#[derive(Debug, Clone)]
pub struct BackupStore {
    root_dir: PathBuf,
}

impl BackupStore {
    pub fn new(root_dir: PathBuf) -> Self {
        Self { root_dir }
    }

    pub fn default_store() -> Option<Self> {
        let cfg = default_config_path()?;
        let parent = cfg.parent()?;
        Some(Self::new(parent.join("backups")))
    }

    pub fn root_dir(&self) -> &Path {
        &self.root_dir
    }

    /// Writes `snapshot` as pretty-printed JSON and returns the saved file path.
    pub fn save(&self, snapshot: &BackupSnapshot) -> Result<PathBuf, BackupError> {
        fs::create_dir_all(&self.root_dir)?;
        let path = self.root_dir.join(format!("{}.json", snapshot.id));
        let json = serde_json::to_string_pretty(snapshot)?;
        fs::write(&path, json)?;
        Ok(path)
    }

    /// Loads a single snapshot file from disk.
    pub fn load(path: &Path) -> Result<BackupSnapshot, BackupError> {
        let content = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&content)?)
    }

    /// Lists all snapshots in the store, newest first.
    pub fn list(&self) -> Result<Vec<(PathBuf, BackupSnapshot)>, BackupError> {
        if !self.root_dir.exists() {
            return Ok(Vec::new());
        }
        let mut items = Vec::new();
        for entry in fs::read_dir(&self.root_dir)? {
            let path = entry?.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            if let Ok(snapshot) = Self::load(&path) {
                items.push((path, snapshot));
            }
        }
        items.sort_by(|a, b| {
            b.1.created_unix_secs
                .cmp(&a.1.created_unix_secs)
                .then_with(|| b.1.id.cmp(&a.1.id))
        });
        Ok(items)
    }
}
