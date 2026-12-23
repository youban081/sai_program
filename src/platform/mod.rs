use std::path::PathBuf;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(any(target_os = "linux", test))]
pub mod linux_parse;
#[cfg(windows)]
mod windows;

/// Returns true when the current process runs with elevated (Admin/root) privileges.
pub fn is_elevated() -> bool {
    #[cfg(windows)]
    {
        windows::is_elevated()
    }
    #[cfg(target_os = "linux")]
    {
        linux::is_elevated()
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        false
    }
}

/// Returns candidate OS temporary directories for the current user/session.
pub fn temp_dirs() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        windows::temp_dirs()
    }
    #[cfg(target_os = "linux")]
    {
        linux::temp_dirs()
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        vec![std::env::temp_dir()]
    }
}

/// Returns default user cache directories for the current OS.
pub fn default_cache_dirs() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        windows::default_cache_dirs()
    }
    #[cfg(target_os = "linux")]
    {
        linux::default_cache_dirs()
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        Vec::new()
    }
}

pub fn push_unique_existing(dirs: &mut Vec<PathBuf>, candidate: PathBuf) {
    if !candidate.exists() {
        return;
    }
    let normalized = std::fs::canonicalize(&candidate).unwrap_or_else(|_| candidate.clone());
    let already_present = dirs.iter().any(|existing| {
        let existing_norm = std::fs::canonicalize(existing).unwrap_or_else(|_| existing.clone());
        if cfg!(windows) {
            existing_norm
                .to_string_lossy()
                .eq_ignore_ascii_case(&normalized.to_string_lossy())
        } else {
            existing_norm == normalized
        }
    });
    if !already_present {
        dirs.push(candidate);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_unique_existing_deduplicates_trailing_separator() {
        let temp = std::env::temp_dir();
        let with_slash = PathBuf::from(format!("{}{}", temp.display(), std::path::MAIN_SEPARATOR));
        let mut dirs = Vec::new();
        push_unique_existing(&mut dirs, temp);
        push_unique_existing(&mut dirs, with_slash);
        assert_eq!(dirs.len(), 1);
    }
}
