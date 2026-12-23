use sai_program::config::{AppConfig, Whitelist};
use sai_program::safety::{
    format_bytes, is_path_whitelisted, is_process_whitelisted, is_startup_whitelisted,
    CleanupCandidate, CleanupCategory, CleanupPlan, ExecutionMode,
};
use sai_program::scanner::{scan_directory, ScanErrorKind, ScanOptions};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_temp_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("sai_program_test_{name}_{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn config_missing_file_returns_default_dry_run() {
    let path = std::env::temp_dir().join("sai_program_nonexistent_config_12345.json");
    let _ = fs::remove_file(&path);
    let cfg = AppConfig::load_from_file(&path).unwrap();
    assert!(cfg.dry_run_default);
    assert_eq!(cfg.whitelist, Whitelist::default());
}

#[test]
fn config_json_round_trip() {
    let dir = unique_temp_dir("config_roundtrip");
    let path = dir.join("nested").join("config.json");

    let cfg = AppConfig {
        whitelist: Whitelist {
            paths: vec![PathBuf::from("keep_dir")],
            file_names: vec!["important.log".to_string()],
            processes: vec!["explorer.exe".to_string()],
            startup_items: vec!["SecurityHealth".to_string()],
        },
        dry_run_default: true,
        max_scan_depth: Some(4),
        language: None,
    };

    cfg.save_to_file(&path).unwrap();
    let loaded = AppConfig::load_from_file(&path).unwrap();
    assert_eq!(loaded, cfg);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn whitelist_respects_path_component_boundaries() {
    let whitelist = Whitelist {
        paths: vec![PathBuf::from("root/keep")],
        file_names: vec!["lockfile.tmp".to_string()],
        processes: vec!["Code.exe".to_string()],
        startup_items: vec!["OneDrive".to_string()],
    };

    assert!(is_path_whitelisted(PathBuf::from("root/keep").as_path(), &whitelist));
    assert!(is_path_whitelisted(
        PathBuf::from("root/keep/child.tmp").as_path(),
        &whitelist
    ));
    assert!(!is_path_whitelisted(
        PathBuf::from("root/keep_other/child.tmp").as_path(),
        &whitelist
    ));
    assert!(is_path_whitelisted(
        PathBuf::from("anywhere/lockfile.tmp").as_path(),
        &whitelist
    ));
    assert!(is_process_whitelisted("Code.exe", &whitelist));
    assert!(is_startup_whitelisted("OneDrive", &whitelist));
    if cfg!(windows) {
        assert!(is_process_whitelisted("code.exe", &whitelist));
    }
}

#[test]
fn cleanup_plan_filters_whitelisted_candidates() {
    let whitelist = Whitelist {
        paths: vec![PathBuf::from("cache/keep")],
        ..Whitelist::default()
    };

    let candidates = vec![
        CleanupCandidate {
            path: PathBuf::from("cache/keep/a.tmp"),
            size_bytes: 512,
            modified: None,
            category: CleanupCategory::Temp,
            is_dir: false,
        },
        CleanupCandidate {
            path: PathBuf::from("cache/remove/b.tmp"),
            size_bytes: 2048,
            modified: None,
            category: CleanupCategory::Cache,
            is_dir: false,
        },
    ];

    let plan = CleanupPlan::from_candidates(ExecutionMode::DryRun, candidates, &whitelist);
    assert_eq!(plan.included.len(), 1);
    assert_eq!(plan.skipped_whitelist.len(), 1);
    assert_eq!(plan.total_bytes(), 2048);
    assert!(plan.preview_summary().contains("DRY-RUN"));
    assert_eq!(format_bytes(1024), "1.00 KB");
}

#[test]
fn scanner_walks_files_and_respects_max_depth() {
    let dir = unique_temp_dir("scanner_depth");
    let sub = dir.join("sub");
    let deep = sub.join("deep");
    fs::create_dir_all(&deep).unwrap();
    fs::write(dir.join("top.bin"), vec![0u8; 10]).unwrap();
    fs::write(sub.join("mid.bin"), vec![0u8; 20]).unwrap();
    fs::write(deep.join("bot.bin"), vec![0u8; 30]).unwrap();

    let shallow = scan_directory(
        &dir,
        &ScanOptions {
            follow_symlinks: false,
            max_depth: Some(0),
        },
    );
    assert_eq!(shallow.entries.len(), 1);
    assert_eq!(shallow.total_bytes, 10);

    let full = scan_directory(&dir, &ScanOptions::default());
    assert_eq!(full.entries.len(), 3);
    assert_eq!(full.total_bytes, 60);
    assert!(full.errors.is_empty());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn scanner_records_missing_root_error_without_panicking() {
    let missing = std::env::temp_dir().join("sai_program_missing_root_98765");
    let res = scan_directory(&missing, &ScanOptions::default());
    assert!(res.entries.is_empty());
    assert_eq!(res.errors.len(), 1);
    assert_eq!(res.errors[0].kind, ScanErrorKind::NotFound);
}
