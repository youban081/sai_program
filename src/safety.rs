use crate::config::Whitelist;
use std::path::{Component, Path, PathBuf};
use std::time::SystemTime;

/// Controls whether an operation only previews changes or actually mutates the system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionMode {
    DryRun,
    Execute,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CleanupCategory {
    Temp,
    Cache,
    Other,
}

/// A file or directory proposed for cleanup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanupCandidate {
    pub path: PathBuf,
    pub size_bytes: u64,
    pub modified: Option<SystemTime>,
    pub category: CleanupCategory,
    pub is_dir: bool,
}

/// Preview/execution plan produced after applying whitelist safety rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanupPlan {
    pub mode: ExecutionMode,
    pub included: Vec<CleanupCandidate>,
    pub skipped_whitelist: Vec<PathBuf>,
}

impl CleanupPlan {
    pub fn from_candidates(
        mode: ExecutionMode,
        candidates: Vec<CleanupCandidate>,
        whitelist: &Whitelist,
    ) -> Self {
        if whitelist.paths.is_empty() && whitelist.file_names.is_empty() {
            return Self {
                mode,
                included: candidates,
                skipped_whitelist: Vec::new(),
            };
        }

        let mut included = Vec::with_capacity(candidates.len());
        let mut skipped_whitelist = Vec::new();

        for candidate in candidates {
            if is_path_whitelisted(&candidate.path, whitelist) {
                skipped_whitelist.push(candidate.path);
            } else {
                included.push(candidate);
            }
        }

        Self {
            mode,
            included,
            skipped_whitelist,
        }
    }

    pub fn total_bytes(&self) -> u64 {
        self.included.iter().map(|item| item.size_bytes).sum()
    }

    pub fn preview_summary(&self) -> String {
        let mode_label = match self.mode {
            ExecutionMode::DryRun => "DRY-RUN",
            ExecutionMode::Execute => "EXECUTE",
        };
        format!(
            "[{mode_label}] targets: {} ({}), skipped by whitelist: {}",
            self.included.len(),
            format_bytes(self.total_bytes()),
            self.skipped_whitelist.len()
        )
    }
}

/// Returns true if `path` matches any whitelisted path prefix or file name.
pub fn is_path_whitelisted(path: &Path, whitelist: &Whitelist) -> bool {
    if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
        if whitelist
            .file_names
            .iter()
            .any(|pattern| names_equal(file_name, pattern))
        {
            return true;
        }
    }

    whitelist
        .paths
        .iter()
        .any(|excluded| is_same_or_child(path, excluded))
}

/// Built-in critical OS processes that must never be terminated or deprioritized.
pub fn default_protected_processes() -> &'static [&'static str] {
    #[cfg(windows)]
    {
        &[
            "System",
            "Registry",
            "smss.exe",
            "csrss.exe",
            "wininit.exe",
            "services.exe",
            "lsass.exe",
            "winlogon.exe",
            "dwm.exe",
            "explorer.exe",
        ]
    }
    #[cfg(target_os = "linux")]
    {
        &["systemd", "init", "kthreadd", "dbus-daemon", "sshd"]
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        &["init", "systemd"]
    }
}

/// Returns true if `process_name` is a built-in critical OS process.
pub fn is_system_protected_process(process_name: &str) -> bool {
    default_protected_processes()
        .iter()
        .any(|protected| names_equal(process_name, protected))
}

/// Returns true if `process_name` is protected by either built-in rules or the user whitelist.
pub fn is_process_whitelisted(process_name: &str, whitelist: &Whitelist) -> bool {
    is_system_protected_process(process_name)
        || whitelist
            .processes
            .iter()
            .any(|pattern| names_equal(process_name, pattern))
}

/// Returns true if `startup_name` is protected by the whitelist.
pub fn is_startup_whitelisted(startup_name: &str, whitelist: &Whitelist) -> bool {
    whitelist
        .startup_items
        .iter()
        .any(|pattern| names_equal(startup_name, pattern))
}

fn names_equal(a: &str, b: &str) -> bool {
    if cfg!(windows) {
        a.eq_ignore_ascii_case(b)
    } else {
        a == b
    }
}

/// Checks component-wise prefix equality so `/keep` does not accidentally match `/keep_other`.
fn is_same_or_child(path: &Path, base: &Path) -> bool {
    let mut path_comps = path.components();
    for base_comp in base.components() {
        let Some(path_comp) = path_comps.next() else {
            return false;
        };
        if !components_equal(path_comp, base_comp) {
            return false;
        }
    }
    true
}

fn components_equal(a: Component<'_>, b: Component<'_>) -> bool {
    if cfg!(windows) {
        match (a, b) {
            (Component::Normal(x), Component::Normal(y)) => {
                x.to_string_lossy().eq_ignore_ascii_case(&y.to_string_lossy())
            }
            (Component::Prefix(x), Component::Prefix(y)) => x
                .as_os_str()
                .to_string_lossy()
                .eq_ignore_ascii_case(&y.as_os_str().to_string_lossy()),
            _ => a == b,
        }
    } else {
        a == b
    }
}

/// Formats a byte count into a human-readable string (base 1024).
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit_idx = 0;

    while value >= 1024.0 && unit_idx < UNITS.len() - 1 {
        value /= 1024.0;
        unit_idx += 1;
    }

    if unit_idx == 0 {
        format!("{bytes} {}", UNITS[unit_idx])
    } else {
        format!("{value:.2} {}", UNITS[unit_idx])
    }
}
