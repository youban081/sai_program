use super::{linux_parse, push_unique_existing};
use std::fs;
use std::path::PathBuf;

pub fn is_elevated() -> bool {
    let Ok(status) = fs::read_to_string("/proc/self/status") else {
        return false;
    };
    matches!(linux_parse::parse_effective_uid(&status), Some(0))
}

pub fn temp_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(val) = std::env::var_os("TMPDIR") {
        push_unique_existing(&mut dirs, PathBuf::from(val));
    }
    push_unique_existing(&mut dirs, PathBuf::from("/tmp"));
    push_unique_existing(&mut dirs, std::env::temp_dir());
    dirs
}

pub fn default_cache_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME") {
        push_unique_existing(&mut dirs, PathBuf::from(xdg));
    } else if let Some(home) = std::env::var_os("HOME") {
        push_unique_existing(&mut dirs, PathBuf::from(home).join(".cache"));
    }
    dirs
}
