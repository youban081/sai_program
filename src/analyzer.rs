use crate::scanner::{scan_directory, ScanEntry, ScanError, ScanOptions, ScanResult};
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, SystemTime};

/// Filter criteria for large / stale file analysis.
#[derive(Debug, Clone)]
pub struct AnalysisFilter {
    /// Only include files with `size_bytes >= min_size_bytes`.
    pub min_size_bytes: u64,
    /// Only include files whose modification time is at least `min_age` older than now.
    pub min_age: Option<Duration>,
    /// Optional cap on how many matched entries to keep (after sorting largest first).
    pub max_results: Option<usize>,
}

impl Default for AnalysisFilter {
    fn default() -> Self {
        Self {
            min_size_bytes: 0,
            min_age: None,
            max_results: None,
        }
    }
}

/// Aggregated result of parallel scanning + filtering.
#[derive(Debug, Clone, Default)]
pub struct AnalysisReport {
    /// Matched entries sorted descending by `size_bytes`.
    pub matches: Vec<ScanEntry>,
    pub matched_bytes: u64,
    pub total_scanned_files: usize,
    pub total_scanned_bytes: u64,
    pub skipped_symlinks: usize,
    pub errors: Vec<ScanError>,
}

/// Scans `roots` in parallel using `std::thread::scope` (no external thread-pool crate).
pub fn scan_parallel(
    roots: &[PathBuf],
    options: &ScanOptions,
    max_workers: Option<usize>,
) -> ScanResult {
    if roots.is_empty() {
        return ScanResult::default();
    }

    let work_items = expand_roots_for_parallelism(roots, options);
    let default_workers = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .min(8);
    let worker_count = max_workers
        .unwrap_or(default_workers)
        .max(1)
        .min(work_items.len().max(1));

    if worker_count == 1 || work_items.len() <= 1 {
        let mut combined = ScanResult::default();
        for item in work_items {
            match item {
                WorkItem::Dir { path, max_depth } => {
                    let sub_opts = ScanOptions {
                        follow_symlinks: options.follow_symlinks,
                        max_depth,
                    };
                    merge_scan_result(&mut combined, scan_directory(&path, &sub_opts));
                }
                WorkItem::File(entry) => {
                    combined.total_bytes = combined.total_bytes.saturating_add(entry.size_bytes);
                    combined.entries.push(entry);
                }
            }
        }
        return combined;
    }

    let queue = Mutex::new(VecDeque::from(work_items));
    let combined = Mutex::new(ScanResult::default());

    thread::scope(|scope| {
        for _ in 0..worker_count {
            let queue = &queue;
            let combined = &combined;
            scope.spawn(move || {
                let mut local = ScanResult::default();
                loop {
                    let next = {
                        let Ok(mut guard) = queue.lock() else {
                            break;
                        };
                        guard.pop_front()
                    };
                    let Some(item) = next else {
                        break;
                    };

                    match item {
                        WorkItem::Dir { path, max_depth } => {
                            let sub_opts = ScanOptions {
                                follow_symlinks: options.follow_symlinks,
                                max_depth,
                            };
                            merge_scan_result(&mut local, scan_directory(&path, &sub_opts));
                        }
                        WorkItem::File(entry) => {
                            local.total_bytes = local.total_bytes.saturating_add(entry.size_bytes);
                            local.entries.push(entry);
                        }
                    }
                }

                if let Ok(mut guard) = combined.lock() {
                    merge_scan_result(&mut guard, local);
                }
            });
        }
    });

    combined.into_inner().unwrap_or_default()
}

/// Runs parallel directory scanning and filters for large / stale files.
pub fn analyze_large_and_old(
    roots: &[PathBuf],
    options: &ScanOptions,
    filter: &AnalysisFilter,
    max_workers: Option<usize>,
) -> AnalysisReport {
    let scan = scan_parallel(roots, options, max_workers);
    let total_scanned_files = scan.entries.len();
    let total_scanned_bytes = scan.total_bytes;
    let skipped_symlinks = scan.skipped_symlinks;
    let errors = scan.errors;
    let now = SystemTime::now();

    let mut matches: Vec<ScanEntry> = scan
        .entries
        .into_iter()
        .filter(|entry| entry.size_bytes >= filter.min_size_bytes)
        .filter(|entry| match filter.min_age {
            None => true,
            Some(min_age) => entry
                .modified
                .and_then(|mtime| now.duration_since(mtime).ok())
                .map(|age| age >= min_age)
                .unwrap_or(false),
        })
        .collect();

    let cmp = |a: &ScanEntry, b: &ScanEntry| {
        b.size_bytes
            .cmp(&a.size_bytes)
            .then_with(|| a.path.cmp(&b.path))
    };

    if let Some(limit) = filter.max_results {
        if limit == 0 {
            matches.clear();
        } else if limit < matches.len() {
            matches.select_nth_unstable_by(limit, cmp);
            matches.truncate(limit);
            matches.sort_unstable_by(cmp);
        } else {
            matches.sort_unstable_by(cmp);
        }
    } else {
        matches.sort_unstable_by(cmp);
    }

    let matched_bytes = matches
        .iter()
        .fold(0u64, |acc, item| acc.saturating_add(item.size_bytes));

    AnalysisReport {
        matches,
        matched_bytes,
        total_scanned_files,
        total_scanned_bytes,
        skipped_symlinks,
        errors,
    }
}

enum WorkItem {
    Dir {
        path: PathBuf,
        max_depth: Option<usize>,
    },
    File(ScanEntry),
}

fn expand_roots_for_parallelism(roots: &[PathBuf], options: &ScanOptions) -> Vec<WorkItem> {
    if roots.len() > 1 || options.max_depth == Some(0) {
        return roots
            .iter()
            .map(|p| WorkItem::Dir {
                path: p.clone(),
                max_depth: options.max_depth,
            })
            .collect();
    }

    let root = &roots[0];
    let mut items = Vec::new();
    let Ok(read_dir) = fs::read_dir(root) else {
        return vec![WorkItem::Dir {
            path: root.clone(),
            max_depth: options.max_depth,
        }];
    };

    let child_max_depth = options.max_depth.map(|d| d.saturating_sub(1));
    let mut saw_any = false;
    for entry in read_dir.flatten() {
        saw_any = true;
        let path = entry.path();
        if let Ok(ft) = entry.file_type() {
            if ft.is_symlink() && !options.follow_symlinks {
                continue;
            }
            if ft.is_dir() {
                items.push(WorkItem::Dir {
                    path,
                    max_depth: child_max_depth,
                });
            } else if ft.is_file() {
                if let Ok(meta) = entry.metadata() {
                    items.push(WorkItem::File(ScanEntry {
                        path,
                        size_bytes: meta.len(),
                        modified: meta.modified().ok(),
                        is_dir: false,
                    }));
                }
            } else if ft.is_symlink() {
                if let Ok(meta) = fs::metadata(&path) {
                    if meta.is_dir() {
                        items.push(WorkItem::Dir {
                            path,
                            max_depth: child_max_depth,
                        });
                    } else if meta.is_file() {
                        items.push(WorkItem::File(ScanEntry {
                            path,
                            size_bytes: meta.len(),
                            modified: meta.modified().ok(),
                            is_dir: false,
                        }));
                    }
                }
            }
        }
    }

    if !saw_any {
        return vec![WorkItem::Dir {
            path: Path::new(root).to_path_buf(),
            max_depth: options.max_depth,
        }];
    }
    items
}

fn merge_scan_result(target: &mut ScanResult, mut other: ScanResult) {
    target.total_bytes = target.total_bytes.saturating_add(other.total_bytes);
    target.skipped_symlinks += other.skipped_symlinks;
    target.entries.append(&mut other.entries);
    target.errors.append(&mut other.errors);
}
