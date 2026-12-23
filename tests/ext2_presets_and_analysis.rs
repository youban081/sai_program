use sai_program::analyzer::AnalysisReport;
use sai_program::config::AppConfig;
use sai_program::monitor::SystemSnapshot;
use sai_program::presets::{collect_preset_candidates, discover_cache_presets, CachePreset, CachePresetGroup};
use sai_program::safety::{CleanupCategory, CleanupPlan, ExecutionMode};
use sai_program::scanner::{ScanEntry, ScanOptions};
use sai_program::tui::{render_frame, ActiveTab, AppState};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_temp_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("sai_program_ext2_{name}_{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn discover_cache_presets_returns_existing_paths_only() {
    let presets = discover_cache_presets();
    for preset in presets {
        assert!(preset.path.exists(), "preset path must exist: {}", preset.path.display());
    }
}

#[test]
fn collect_preset_candidates_marks_cache_category() {
    let dir = unique_temp_dir("preset_collect");
    fs::write(dir.join("blob.cache"), vec![0u8; 512]).unwrap();

    let presets = vec![CachePreset {
        id: "demo",
        label: "Demo Browser Cache",
        group: CachePresetGroup::Browser,
        path: dir.clone(),
    }];

    let (candidates, _symlinks, errors) =
        collect_preset_candidates(&presets, &ScanOptions::default());
    assert_eq!(errors, 0);
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].size_bytes, 512);
    assert_eq!(candidates[0].category, CleanupCategory::Cache);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn cleanup_tab_renders_large_file_breakdown_and_preset_labels() {
    let mut state = AppState::new(AppConfig::default(), SystemSnapshot::default());
    state.active_tab = ActiveTab::Cleanup;

    state.large_report = Some(AnalysisReport {
        matches: vec![ScanEntry {
            path: PathBuf::from("huge_dump.bin"),
            size_bytes: 50 * 1024 * 1024,
            modified: None,
            is_dir: false,
        }],
        matched_bytes: 50 * 1024 * 1024,
        total_scanned_files: 10,
        total_scanned_bytes: 60 * 1024 * 1024,
        skipped_symlinks: 0,
        errors: Vec::new(),
    });
    let large_frame = render_frame(&state, 80, 24);
    assert!(large_frame.iter().any(|l| l.contains("Large File Breakdown")));
    assert!(large_frame.iter().any(|l| l.contains("huge_dump.bin")));

    state.large_report = None;
    state.discovered_presets = vec![CachePreset {
        id: "cargo",
        label: "Cargo Registry Cache",
        group: CachePresetGroup::DevTools,
        path: PathBuf::from("demo_cache"),
    }];
    state.pending_plan = Some(CleanupPlan {
        mode: ExecutionMode::DryRun,
        included: Vec::new(),
        skipped_whitelist: Vec::new(),
    });
    let preset_frame = render_frame(&state, 80, 24);
    assert!(preset_frame.iter().any(|l| l.contains("Cargo Registry Cache")));
}
