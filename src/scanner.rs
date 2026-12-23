use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::SystemTime;

/// Shared progress counters and cancellation token for background scans.
#[derive(Debug, Clone, Default)]
pub struct ScanProgress {
    pub scanned_files: Arc<AtomicUsize>,
    pub scanned_bytes: Arc<AtomicU64>,
    pub cancel: Arc<AtomicBool>,
}

impl ScanProgress {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    pub fn is_canceled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    pub fn files(&self) -> usize {
        self.scanned_files.load(Ordering::Relaxed)
    }

    pub fn bytes(&self) -> u64 {
        self.scanned_bytes.load(Ordering::Relaxed)
    }
}

/// Controls recursive directory traversal behavior.
#[derive(Debug, Clone, Default)]
pub struct ScanOptions {
    /// Whether to follow symbolic links to directories. Defaults to `false`.
    pub follow_symlinks: bool,
    /// Optional max recursion depth relative to `root` (`Some(0)` scans direct children only).
    pub max_depth: Option<usize>,
}

/// Metadata snapshot collected for a discovered file or directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanEntry {
    pub path: PathBuf,
    pub size_bytes: u64,
    pub modified: Option<SystemTime>,
    pub is_dir: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanError {
    pub path: PathBuf,
    pub kind: ScanErrorKind,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanErrorKind {
    PermissionDenied,
    NotFound,
    Other,
}

impl ScanError {
    fn from_io(path: PathBuf, err: io::Error) -> Self {
        let kind = match err.kind() {
            io::ErrorKind::PermissionDenied => ScanErrorKind::PermissionDenied,
            io::ErrorKind::NotFound => ScanErrorKind::NotFound,
            _ => ScanErrorKind::Other,
        };
        Self {
            path,
            kind,
            message: err.to_string(),
        }
    }
}

/// Aggregated result of scanning a directory tree.
#[derive(Debug, Clone, Default)]
pub struct ScanResult {
    pub entries: Vec<ScanEntry>,
    pub total_bytes: u64,
    pub skipped_symlinks: usize,
    pub errors: Vec<ScanError>,
}

/// Recursively scans `root` using only `std::fs::read_dir`.
///
/// Uses an explicit stack to avoid call-stack overflow on deep directory trees,
/// skips unreadable entries instead of aborting, and guards against symlink cycles.
pub fn scan_directory(root: &Path, options: &ScanOptions) -> ScanResult {
    scan_directory_with_progress(root, options, None).0
}

/// Like [`scan_directory`], but updates live counters and stops early when `progress` is canceled.
/// Returns `(result, canceled)`.
pub fn scan_directory_with_progress(
    root: &Path,
    options: &ScanOptions,
    progress: Option<&ScanProgress>,
) -> (ScanResult, bool) {
    let mut result = ScanResult::default();
    let mut visited_dirs: HashSet<PathBuf> = HashSet::new();
    let mut canceled = false;

    if options.follow_symlinks {
        if let Ok(canon) = fs::canonicalize(root) {
            visited_dirs.insert(canon);
        }
    }

    let mut stack: Vec<(PathBuf, usize)> = vec![(root.to_path_buf(), 0)];

    while let Some((dir_path, depth)) = stack.pop() {
        if progress.is_some_and(ScanProgress::is_canceled) {
            canceled = true;
            break;
        }
        let read_dir = match fs::read_dir(&dir_path) {
            Ok(iter) => iter,
            Err(err) => {
                result.errors.push(ScanError::from_io(dir_path, err));
                continue;
            }
        };

        let mut batch_files = 0usize;
        let mut batch_bytes = 0u64;

        for (item_idx, item) in read_dir.enumerate() {
            if (item_idx & 63) == 0 && progress.is_some_and(ScanProgress::is_canceled) {
                canceled = true;
                break;
            }
            let entry = match item {
                Ok(entry) => entry,
                Err(err) => {
                    result.errors.push(ScanError::from_io(dir_path.clone(), err));
                    continue;
                }
            };

            let path = entry.path();
            let file_type = match entry.file_type() {
                Ok(ft) => ft,
                Err(err) => {
                    result.errors.push(ScanError::from_io(path, err));
                    continue;
                }
            };

            if file_type.is_symlink() {
                if !options.follow_symlinks {
                    result.skipped_symlinks += 1;
                    continue;
                }

                let target_meta = match fs::metadata(&path) {
                    Ok(meta) => meta,
                    Err(err) => {
                        result.errors.push(ScanError::from_io(path, err));
                        continue;
                    }
                };

                if target_meta.is_dir() {
                    match fs::canonicalize(&path) {
                        Ok(canon) => {
                            if !visited_dirs.insert(canon) {
                                result.skipped_symlinks += 1;
                                continue;
                            }
                            if within_depth(depth, options.max_depth) {
                                stack.push((path, depth + 1));
                            }
                        }
                        Err(err) => {
                            result.errors.push(ScanError::from_io(path, err));
                        }
                    }
                } else {
                    let size = target_meta.len();
                    result.total_bytes = result.total_bytes.saturating_add(size);
                    batch_files += 1;
                    batch_bytes = batch_bytes.saturating_add(size);
                    result.entries.push(ScanEntry {
                        path,
                        size_bytes: size,
                        modified: target_meta.modified().ok(),
                        is_dir: false,
                    });
                }
                continue;
            }

            if file_type.is_dir() {
                if within_depth(depth, options.max_depth) {
                    stack.push((path, depth + 1));
                }
            } else if file_type.is_file() {
                let meta = match entry.metadata() {
                    Ok(meta) => meta,
                    Err(err) => {
                        result.errors.push(ScanError::from_io(path, err));
                        continue;
                    }
                };
                let size = meta.len();
                result.total_bytes = result.total_bytes.saturating_add(size);
                batch_files += 1;
                batch_bytes = batch_bytes.saturating_add(size);
                if batch_files >= 64 {
                    if let Some(p) = progress {
                        p.scanned_files.fetch_add(batch_files, Ordering::Relaxed);
                        p.scanned_bytes.fetch_add(batch_bytes, Ordering::Relaxed);
                    }
                    batch_files = 0;
                    batch_bytes = 0;
                }
                result.entries.push(ScanEntry {
                    path,
                    size_bytes: size,
                    modified: meta.modified().ok(),
                    is_dir: false,
                });
            }
        }
        if batch_files > 0 {
            if let Some(p) = progress {
                p.scanned_files.fetch_add(batch_files, Ordering::Relaxed);
                p.scanned_bytes.fetch_add(batch_bytes, Ordering::Relaxed);
            }
        }
        if canceled {
            break;
        }
    }

    (result, canceled)
}

fn within_depth(current_depth: usize, max_depth: Option<usize>) -> bool {
    match max_depth {
        Some(limit) => current_depth < limit,
        None => true,
    }
}
