use crate::platform::push_unique_existing;
use crate::safety::{CleanupCandidate, CleanupCategory};
use crate::scanner::{scan_directory, ScanOptions};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CachePresetGroup {
    Browser,
    DevTools,
}

impl CachePresetGroup {
    pub fn label(self) -> &'static str {
        match self {
            CachePresetGroup::Browser => "Browser",
            CachePresetGroup::DevTools => "DevTools",
        }
    }
}

/// Discovered cache directory belonging to a known browser or developer tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachePreset {
    pub id: &'static str,
    pub label: &'static str,
    pub group: CachePresetGroup,
    pub path: PathBuf,
}

/// Discovers existing browser and developer-tool cache directories for the current OS.
pub fn discover_cache_presets() -> Vec<CachePreset> {
    let mut presets = Vec::new();
    let mut seen_paths = Vec::new();

    for (id, label, group, path) in candidate_preset_paths() {
        let before = seen_paths.len();
        push_unique_existing(&mut seen_paths, path.clone());
        if seen_paths.len() > before {
            presets.push(CachePreset {
                id,
                label,
                group,
                path,
            });
        }
    }

    presets
}

/// Scans the given preset directories (read-only) and converts results into `CleanupCandidate`s.
pub fn collect_preset_candidates(
    presets: &[CachePreset],
    options: &ScanOptions,
) -> (Vec<CleanupCandidate>, usize, usize) {
    let mut candidates = Vec::new();
    let mut skipped_symlinks = 0usize;
    let mut scan_errors = 0usize;

    for preset in presets {
        let res = scan_directory(&preset.path, options);
        skipped_symlinks += res.skipped_symlinks;
        scan_errors += res.errors.len();
        candidates.extend(res.entries.into_iter().map(|entry| CleanupCandidate {
            path: entry.path,
            size_bytes: entry.size_bytes,
            modified: entry.modified,
            category: CleanupCategory::Cache,
            is_dir: entry.is_dir,
        }));
    }

    (candidates, skipped_symlinks, scan_errors)
}

#[cfg(windows)]
fn candidate_preset_paths() -> Vec<(&'static str, &'static str, CachePresetGroup, PathBuf)> {
    let mut list = Vec::new();

    if let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        list.push((
            "chrome",
            "Google Chrome Cache",
            CachePresetGroup::Browser,
            local.join("Google").join("Chrome").join("User Data").join("Default").join("Cache"),
        ));
        list.push((
            "edge",
            "Microsoft Edge Cache",
            CachePresetGroup::Browser,
            local.join("Microsoft").join("Edge").join("User Data").join("Default").join("Cache"),
        ));
        list.push((
            "brave",
            "Brave Browser Cache",
            CachePresetGroup::Browser,
            local
                .join("BraveSoftware")
                .join("Brave-Browser")
                .join("User Data")
                .join("Default")
                .join("Cache"),
        ));
        list.push((
            "firefox",
            "Firefox Profiles Cache",
            CachePresetGroup::Browser,
            local.join("Mozilla").join("Firefox").join("Profiles"),
        ));
        list.push((
            "npm",
            "npm Cache",
            CachePresetGroup::DevTools,
            local.join("npm-cache"),
        ));
        list.push((
            "pip",
            "pip Cache",
            CachePresetGroup::DevTools,
            local.join("pip").join("Cache"),
        ));
    }

    let cargo_home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join(".cargo")));
    if let Some(cargo) = cargo_home {
        list.push((
            "cargo",
            "Cargo Registry Cache",
            CachePresetGroup::DevTools,
            cargo.join("registry").join("cache"),
        ));
    }

    list
}

#[cfg(target_os = "linux")]
fn candidate_preset_paths() -> Vec<(&'static str, &'static str, CachePresetGroup, PathBuf)> {
    let mut list = Vec::new();
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let xdg_cache = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| home.as_ref().map(|h| h.join(".cache")));

    if let Some(cache) = &xdg_cache {
        list.push((
            "chrome",
            "Google Chrome Cache",
            CachePresetGroup::Browser,
            cache.join("google-chrome"),
        ));
        list.push((
            "chromium",
            "Chromium Cache",
            CachePresetGroup::Browser,
            cache.join("chromium"),
        ));
        list.push((
            "brave",
            "Brave Browser Cache",
            CachePresetGroup::Browser,
            cache.join("BraveSoftware").join("Brave-Browser"),
        ));
        list.push((
            "firefox",
            "Firefox Cache",
            CachePresetGroup::Browser,
            cache.join("mozilla").join("firefox"),
        ));
        list.push((
            "pip",
            "pip Cache",
            CachePresetGroup::DevTools,
            cache.join("pip"),
        ));
    }

    if let Some(h) = &home {
        list.push((
            "npm",
            "npm Cache",
            CachePresetGroup::DevTools,
            h.join(".npm"),
        ));
    }

    let cargo_home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| home.map(|h| h.join(".cargo")));
    if let Some(cargo) = cargo_home {
        list.push((
            "cargo",
            "Cargo Registry Cache",
            CachePresetGroup::DevTools,
            cargo.join("registry").join("cache"),
        ));
    }

    list
}

#[cfg(not(any(windows, target_os = "linux")))]
fn candidate_preset_paths() -> Vec<(&'static str, &'static str, CachePresetGroup, PathBuf)> {
    Vec::new()
}
