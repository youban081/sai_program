use crate::config::Whitelist;
use crate::platform;
use crate::safety::{is_path_whitelisted, CleanupCandidate, CleanupCategory, CleanupPlan, ExecutionMode};
use crate::scanner::{scan_directory, ScanOptions};
use crate::trash::{move_to_trash, DeleteStrategy};
use std::fs;
use std::path::PathBuf;

/// Result of attempting to delete a single candidate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanupFailure {
    pub path: PathBuf,
    pub message: String,
}

/// Summary returned by [`execute_cleanup_plan`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CleanupReport {
    pub dry_run: bool,
    pub deleted_count: usize,
    pub freed_bytes: u64,
    pub skipped_whitelist: Vec<PathBuf>,
    pub failures: Vec<CleanupFailure>,
}

/// Error returned when a caller tries to execute cleanup without satisfying safety preconditions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CleanupGuardError {
    NotConfirmed,
}

impl std::fmt::Display for CleanupGuardError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CleanupGuardError::NotConfirmed => {
                write!(f, "cleanup execution requires explicit user confirmation")
            }
        }
    }
}

impl std::error::Error for CleanupGuardError {}

/// Collects temp (and optionally cache) cleanup candidates using OS-specific directories.
pub fn collect_temp_and_cache_candidates(
    include_cache: bool,
    options: &ScanOptions,
) -> (Vec<CleanupCandidate>, usize, usize) {
    let mut candidates = Vec::new();
    let mut skipped_symlinks = 0usize;
    let mut scan_errors = 0usize;

    for dir in platform::temp_dirs() {
        let res = scan_directory(&dir, options);
        skipped_symlinks += res.skipped_symlinks;
        scan_errors += res.errors.len();
        candidates.extend(res.entries.into_iter().map(|entry| CleanupCandidate {
            path: entry.path,
            size_bytes: entry.size_bytes,
            modified: entry.modified,
            category: CleanupCategory::Temp,
            is_dir: entry.is_dir,
        }));
    }

    if include_cache {
        for dir in platform::default_cache_dirs() {
            let res = scan_directory(&dir, options);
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
    }

    (candidates, skipped_symlinks, scan_errors)
}

/// Executes a [`CleanupPlan`] safely.
///
/// - When `plan.mode == ExecutionMode::DryRun`, nothing is deleted and a dry-run report is returned.
/// - When `plan.mode == ExecutionMode::Execute`, `confirmed` must be `true`, otherwise
///   [`CleanupGuardError::NotConfirmed`] is returned.
/// - Whitelist rules are re-checked immediately before each deletion (defense-in-depth).
pub fn execute_cleanup_plan(
    plan: &CleanupPlan,
    whitelist: &Whitelist,
    confirmed: bool,
) -> Result<CleanupReport, CleanupGuardError> {
    execute_cleanup_plan_with_strategy(plan, whitelist, confirmed, DeleteStrategy::Permanent)
}

/// Executes a [`CleanupPlan`] using either recoverable trash move or permanent deletion.
pub fn execute_cleanup_plan_with_strategy(
    plan: &CleanupPlan,
    whitelist: &Whitelist,
    confirmed: bool,
    strategy: DeleteStrategy,
) -> Result<CleanupReport, CleanupGuardError> {
    if plan.mode == ExecutionMode::DryRun {
        return Ok(CleanupReport {
            dry_run: true,
            deleted_count: 0,
            freed_bytes: 0,
            skipped_whitelist: plan.skipped_whitelist.clone(),
            failures: Vec::new(),
        });
    }

    if !confirmed {
        return Err(CleanupGuardError::NotConfirmed);
    }

    let mut report = CleanupReport {
        dry_run: false,
        skipped_whitelist: plan.skipped_whitelist.clone(),
        ..CleanupReport::default()
    };

    for candidate in &plan.included {
        if is_path_whitelisted(&candidate.path, whitelist) {
            report.skipped_whitelist.push(candidate.path.clone());
            continue;
        }

        let remove_res = match strategy {
            DeleteStrategy::Trash => move_to_trash(&candidate.path).map(|_| ()),
            DeleteStrategy::Permanent => {
                if candidate.is_dir {
                    fs::remove_dir_all(&candidate.path)
                } else {
                    fs::remove_file(&candidate.path)
                }
            }
        };

        match remove_res {
            Ok(()) => {
                report.deleted_count += 1;
                report.freed_bytes = report.freed_bytes.saturating_add(candidate.size_bytes);
            }
            Err(err) => {
                report.failures.push(CleanupFailure {
                    path: candidate.path.clone(),
                    message: err.to_string(),
                });
            }
        }
    }

    Ok(report)
}
