use sai_program::analyzer::{analyze_large_and_old, scan_parallel, AnalysisFilter};
use sai_program::cleaner::{execute_cleanup_plan, CleanupGuardError};
use sai_program::config::Whitelist;
use sai_program::duplicates::find_duplicates;
use sai_program::safety::{CleanupCandidate, CleanupCategory, CleanupPlan, ExecutionMode};
use sai_program::scanner::{scan_directory, ScanOptions};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_temp_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("sai_program_s2_{name}_{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn cleaner_refuses_execute_without_confirmation() {
    let dir = unique_temp_dir("confirm_guard");
    let target = dir.join("temp.bin");
    fs::write(&target, b"abc").unwrap();

    let whitelist = Whitelist::default();
    let plan = CleanupPlan::from_candidates(
        ExecutionMode::Execute,
        vec![CleanupCandidate {
            path: target.clone(),
            size_bytes: 3,
            modified: None,
            category: CleanupCategory::Temp,
            is_dir: false,
        }],
        &whitelist,
    );

    let err = execute_cleanup_plan(&plan, &whitelist, false).unwrap_err();
    assert_eq!(err, CleanupGuardError::NotConfirmed);
    assert!(target.exists(), "file must not be deleted without confirmation");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn cleaner_dry_run_never_deletes_and_execute_respects_whitelist() {
    let dir = unique_temp_dir("whitelist_exec");
    let keep = dir.join("keep.tmp");
    let drop_file = dir.join("drop.tmp");
    fs::write(&keep, b"1234").unwrap();
    fs::write(&drop_file, b"123456").unwrap();

    let whitelist = Whitelist {
        file_names: vec!["keep.tmp".to_string()],
        ..Whitelist::default()
    };

    let candidates = vec![
        CleanupCandidate {
            path: keep.clone(),
            size_bytes: 4,
            modified: None,
            category: CleanupCategory::Temp,
            is_dir: false,
        },
        CleanupCandidate {
            path: drop_file.clone(),
            size_bytes: 6,
            modified: None,
            category: CleanupCategory::Temp,
            is_dir: false,
        },
    ];

    let dry_plan =
        CleanupPlan::from_candidates(ExecutionMode::DryRun, candidates.clone(), &Whitelist::default());
    let dry_report = execute_cleanup_plan(&dry_plan, &whitelist, true).unwrap();
    assert!(dry_report.dry_run);
    assert_eq!(dry_report.deleted_count, 0);
    assert!(keep.exists());
    assert!(drop_file.exists());

    // Even if plan was built with an empty whitelist, execute_cleanup_plan re-checks whitelist.
    let exec_plan =
        CleanupPlan::from_candidates(ExecutionMode::Execute, candidates, &Whitelist::default());
    let exec_report = execute_cleanup_plan(&exec_plan, &whitelist, true).unwrap();
    assert!(!exec_report.dry_run);
    assert_eq!(exec_report.deleted_count, 1);
    assert_eq!(exec_report.freed_bytes, 6);
    assert_eq!(exec_report.skipped_whitelist.len(), 1);
    assert!(keep.exists());
    assert!(!drop_file.exists());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn parallel_analyzer_matches_and_sorts_largest_first() {
    let dir = unique_temp_dir("parallel_analyzer");
    let d1 = dir.join("a");
    let d2 = dir.join("b");
    let d3 = dir.join("c");
    fs::create_dir_all(&d1).unwrap();
    fs::create_dir_all(&d2).unwrap();
    fs::create_dir_all(&d3).unwrap();

    fs::write(d1.join("small.bin"), vec![1u8; 100]).unwrap();
    fs::write(d2.join("medium.bin"), vec![2u8; 500]).unwrap();
    fs::write(d3.join("large.bin"), vec![3u8; 1000]).unwrap();

    let scan = scan_parallel(&[dir.clone()], &ScanOptions::default(), Some(3));
    assert_eq!(scan.entries.len(), 3);
    assert_eq!(scan.total_bytes, 1600);

    let report = analyze_large_and_old(
        &[dir.clone()],
        &ScanOptions::default(),
        &AnalysisFilter {
            min_size_bytes: 400,
            min_age: None,
            max_results: Some(2),
        },
        Some(3),
    );
    assert_eq!(report.total_scanned_files, 3);
    assert_eq!(report.total_scanned_bytes, 1600);
    assert_eq!(report.matches.len(), 2);
    assert_eq!(report.matches[0].size_bytes, 1000);
    assert_eq!(report.matches[1].size_bytes, 500);
    assert_eq!(report.matched_bytes, 1500);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn duplicates_groups_same_content_and_skips_unique_sizes() {
    let dir = unique_temp_dir("duplicates");
    fs::write(dir.join("dup1.bin"), b"hello-blake3-world").unwrap();
    fs::write(dir.join("dup2.bin"), b"hello-blake3-world").unwrap();
    fs::write(dir.join("same_len_diff.bin"), b"HELLO-BLAKE3-WORLD").unwrap();
    fs::write(dir.join("unique_len.bin"), b"short").unwrap();
    fs::write(dir.join("empty1.bin"), b"").unwrap();
    fs::write(dir.join("empty2.bin"), b"").unwrap();

    let scan = scan_directory(&dir, &ScanOptions::default());
    let report = find_duplicates(&scan.entries, 1);

    assert_eq!(report.groups.len(), 1);
    assert_eq!(report.groups[0].paths.len(), 2);
    assert_eq!(report.reclaimable_bytes, 18);
    // Only the 3 files sharing size 18 should have been hashed.
    assert_eq!(report.hashed_files, 3);
    assert!(report.errors.is_empty());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn duplicates_large_files_skip_full_hash_when_prefix_differs_and_hash_parallel() {
    let dir = unique_temp_dir("duplicates_large_prehash");
    let size = 16 * 1024;

    let mut dup_a = vec![0x11u8; size];
    let dup_b = dup_a.clone();
    // Same prefix (first 4 KiB), different tail -> must still be full-hashed and separated.
    dup_a[size - 1] = 0x22;
    let same_prefix_diff_tail = dup_a;
    // Different prefix -> must be filtered out before full hashing.
    let diff_prefix_1 = vec![0x33u8; size];
    let diff_prefix_2 = vec![0x44u8; size];

    fs::write(dir.join("dup1.bin"), &dup_b).unwrap();
    fs::write(dir.join("dup2.bin"), &dup_b).unwrap();
    fs::write(dir.join("dup3.bin"), &dup_b).unwrap();
    fs::write(dir.join("same_prefix_diff_tail.bin"), &same_prefix_diff_tail).unwrap();
    fs::write(dir.join("diff1.bin"), &diff_prefix_1).unwrap();
    fs::write(dir.join("diff2.bin"), &diff_prefix_2).unwrap();

    let scan = scan_directory(&dir, &ScanOptions::default());
    let report = find_duplicates(&scan.entries, 1);

    assert_eq!(report.groups.len(), 1);
    assert_eq!(report.groups[0].paths.len(), 3);
    assert_eq!(report.reclaimable_bytes, (size as u64) * 2);
    // Only the 4 files sharing the same 4 KiB prefix should enter full hashing.
    assert_eq!(report.hashed_files, 4);
    assert!(report.errors.is_empty());

    let _ = fs::remove_dir_all(&dir);
}
