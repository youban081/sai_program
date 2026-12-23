use crate::i18n::Language;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Application-wide configuration stored as JSON.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppConfig {
    /// Items excluded from cleanup, termination, or startup disabling.
    #[serde(default)]
    pub whitelist: Whitelist,
    /// When true, destructive actions default to dry-run preview.
    #[serde(default = "default_dry_run")]
    pub dry_run_default: bool,
    /// Optional recursion depth limit for directory scans.
    #[serde(default)]
    pub max_scan_depth: Option<usize>,
    /// Preferred display language (`en`, `ko`, `ja`). `None` falls back to auto-detection.
    #[serde(default)]
    pub language: Option<Language>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            whitelist: Whitelist::default(),
            dry_run_default: true,
            max_scan_depth: None,
            language: None,
        }
    }
}

fn default_dry_run() -> bool {
    true
}

/// Preservation rules for files, folders, processes, and startup items.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Whitelist {
    #[serde(default)]
    pub paths: Vec<PathBuf>,
    #[serde(default)]
    pub file_names: Vec<String>,
    #[serde(default)]
    pub processes: Vec<String>,
    #[serde(default)]
    pub startup_items: Vec<String>,
}

#[derive(Debug)]
pub enum ConfigError {
    Io(io::Error),
    Json(serde_json::Error),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::Io(err) => write!(f, "config I/O error: {err}"),
            ConfigError::Json(err) => write!(f, "config JSON error: {err}"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl From<io::Error> for ConfigError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<serde_json::Error> for ConfigError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

impl AppConfig {
    /// Loads configuration from `path`. Returns [`AppConfig::default`] when the file does not exist.
    pub fn load_from_file(path: &Path) -> Result<Self, ConfigError> {
        match fs::read_to_string(path) {
            Ok(content) => Ok(serde_json::from_str(&content)?),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(err) => Err(err.into()),
        }
    }

    /// Saves configuration to `path` as pretty-printed JSON, creating parent directories if needed.
    pub fn save_to_file(&self, path: &Path) -> Result<(), ConfigError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)?;
        Ok(())
    }
}

/// Returns the default per-user config file path for the current OS.
pub fn default_config_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .map(|dir| dir.join("sai_program").join("config.json"))
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
            .map(|dir| dir.join("sai_program").join("config.json"))
    }
}
