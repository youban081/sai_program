use crate::safety::{CleanupCandidate, CleanupCategory};
use crate::scanner::{scan_directory, ScanOptions};
use std::fs;
use std::path::PathBuf;

/// Candidate leftover directory associated with an uninstalled application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftoverCandidate {
    pub path: PathBuf,
    pub size_bytes: u64,
    pub matched_term: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeftoverError {
    QueryTooShort,
}

impl std::fmt::Display for LeftoverError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LeftoverError::QueryTooShort => {
                write!(f, "app search query must be at least 3 characters long")
            }
        }
    }
}

impl std::error::Error for LeftoverError {}

/// Returns default per-user directories where uninstalled apps often leave remnants.
pub fn default_leftover_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    #[cfg(windows)]
    {
        for key in ["APPDATA", "LOCALAPPDATA"] {
            if let Some(val) = std::env::var_os(key) {
                let p = PathBuf::from(val);
                if p.exists() {
                    roots.push(p);
                }
            }
        }
    }
    #[cfg(target_os = "linux")]
    {
        if let Some(xdg_cfg) = std::env::var_os("XDG_CONFIG_HOME") {
            let p = PathBuf::from(xdg_cfg);
            if p.exists() {
                roots.push(p);
            }
        } else if let Some(home) = std::env::var_os("HOME") {
            let base = PathBuf::from(home);
            for rel in [".config", ".local/share", ".cache"] {
                let p = base.join(rel);
                if p.exists() {
                    roots.push(p);
                }
            }
        }
    }
    roots
}

/// Searches immediate subdirectories of `roots` for names matching `app_name` (read-only).
/// Requires at least 3 non-whitespace characters to prevent overly broad matches.
pub fn find_leftover_dirs(
    roots: &[PathBuf],
    app_name: &str,
    scan_options: &ScanOptions,
) -> Result<Vec<LeftoverCandidate>, LeftoverError> {
    let needle = app_name.trim().to_ascii_lowercase();
    if needle.chars().count() < 3 {
        return Err(LeftoverError::QueryTooShort);
    }

    let mut matches = Vec::new();

    for root in roots {
        let Ok(read_dir) = fs::read_dir(root) else {
            continue;
        };

        for entry in read_dir.flatten() {
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                continue;
            }
            let Some(dir_name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !dir_name.to_ascii_lowercase().contains(&needle) {
                continue;
            }

            let size = scan_directory(&path, scan_options).total_bytes;
            matches.push(LeftoverCandidate {
                path,
                size_bytes: size,
                matched_term: needle.clone(),
            });
        }
    }

    matches.sort_by(|a, b| {
        b.size_bytes
            .cmp(&a.size_bytes)
            .then_with(|| a.path.cmp(&b.path))
    });

    Ok(matches)
}

/// Converts leftover findings into `CleanupCandidate` items for safe Dry-run planning.
pub fn to_cleanup_candidates(leftovers: Vec<LeftoverCandidate>) -> Vec<CleanupCandidate> {
    leftovers
        .into_iter()
        .map(|item| CleanupCandidate {
            path: item.path,
            size_bytes: item.size_bytes,
            modified: None,
            category: CleanupCategory::Other,
            is_dir: true,
        })
        .collect()
}
