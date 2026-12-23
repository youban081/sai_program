use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use sai_program::config::{AppConfig, Whitelist};
use sai_program::leftovers::{find_leftover_dirs, to_cleanup_candidates, LeftoverError};
use sai_program::monitor::SystemSnapshot;
use sai_program::safety::{CleanupCandidate, CleanupCategory, CleanupPlan, ExecutionMode};
use sai_program::scanner::{ScanEntry, ScanOptions};
use sai_program::startup::{StartupEntry, StartupSource};
use sai_program::treemap::render_size_breakdown;
use sai_program::tui::{render_frame, ActiveTab, AppState, TuiPrompt};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_temp_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("sai_program_s5_{name}_{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn leftovers_rejects_short_queries_and_finds_matching_dirs() {
    let dir = unique_temp_dir("leftovers");
    let matched = dir.join("OldDemoApp_Cache");
    let unrelated = dir.join("SystemData");
    fs::create_dir_all(&matched).unwrap();
    fs::create_dir_all(&unrelated).unwrap();
    fs::write(matched.join("blob.dat"), vec![0u8; 256]).unwrap();
    fs::write(unrelated.join("keep.dat"), vec![0u8; 512]).unwrap();

    let err = find_leftover_dirs(&[dir.clone()], "ab", &ScanOptions::default()).unwrap_err();
    assert_eq!(err, LeftoverError::QueryTooShort);

    let found = find_leftover_dirs(&[dir.clone()], "demoapp", &ScanOptions::default()).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].size_bytes, 256);

    let plan = CleanupPlan::from_candidates(
        ExecutionMode::DryRun,
        to_cleanup_candidates(found),
        &Whitelist::default(),
    );
    assert_eq!(plan.included.len(), 1);
    assert_eq!(plan.total_bytes(), 256);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn treemap_renders_proportional_bars_and_other_row() {
    let entries = vec![
        ScanEntry {
            path: PathBuf::from("big.iso"),
            size_bytes: 700,
            modified: None,
            is_dir: false,
        },
        ScanEntry {
            path: PathBuf::from("mid.bin"),
            size_bytes: 200,
            modified: None,
            is_dir: false,
        },
        ScanEntry {
            path: PathBuf::from("small.log"),
            size_bytes: 100,
            modified: None,
            is_dir: false,
        },
    ];

    let lines = render_size_breakdown(&entries, 20, 2);
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains("big.iso"));
    assert!(lines[0].contains("70.0%"));
    assert!(lines[1].contains("[Other: 2 file(s)]"));
    assert!(lines[1].contains("30.0%"));
}

#[test]
fn tui_supports_fourth_startup_tab() {
    let mut state = AppState::new(AppConfig::default(), SystemSnapshot::default());
    state.handle_key(KeyEvent::new(KeyCode::Char('4'), KeyModifiers::NONE), None);
    assert_eq!(state.active_tab, ActiveTab::Startup);
    let frame = render_frame(&state, 80, 24);
    assert!(frame.iter().any(|l| l.contains("[4:Startup]")));
    assert!(frame.iter().any(|l| l.contains("Saved backups:")));
}

#[test]
fn tui_interactive_prompts_for_leftovers_duplicates_and_startup() {
    let dir = unique_temp_dir("tui_actions");
    let dup_a = dir.join("a.bin");
    let dup_b = dir.join("b.bin");
    let payload = vec![42u8; 2048];
    fs::write(&dup_a, &payload).unwrap();
    fs::write(&dup_b, &payload).unwrap();

    let mut state = AppState::new(AppConfig::default(), SystemSnapshot::default());
    state.handle_key(KeyEvent::new(KeyCode::Char('2'), KeyModifiers::NONE), None);
    assert_eq!(state.active_tab, ActiveTab::Cleanup);

    // Seed pending_plan and trigger duplicate scan with 'u'.
    state.pending_plan = Some(CleanupPlan {
        mode: ExecutionMode::DryRun,
        included: vec![
            CleanupCandidate {
                path: dup_a,
                size_bytes: 2048,
                modified: None,
                category: CleanupCategory::Temp,
                is_dir: false,
            },
            CleanupCandidate {
                path: dup_b,
                size_bytes: 2048,
                modified: None,
                category: CleanupCategory::Temp,
                is_dir: false,
            },
        ],
        skipped_whitelist: Vec::new(),
    });
    state.handle_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::NONE), None);
    let dup_frame = render_frame(&state, 80, 24);
    assert!(dup_frame.iter().any(|l| l.contains("Duplicate Groups (1")));

    // Leftover search prompt opens with 'l', accepts text, cancels on Esc.
    state.handle_key(KeyEvent::new(KeyCode::Char('l'), KeyModifiers::NONE), None);
    assert_eq!(state.prompt, TuiPrompt::LeftoverQuery);
    state.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::NONE), None);
    state.handle_key(KeyEvent::new(KeyCode::Char('o'), KeyModifiers::NONE), None);
    state.handle_key(KeyEvent::new(KeyCode::Char('o'), KeyModifiers::NONE), None);
    assert_eq!(state.leftover_query, "foo");
    state.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE), None);
    assert_eq!(state.prompt, TuiPrompt::None);

    // Startup selection and guarded disable cancel.
    state.active_tab = ActiveTab::Startup;
    state.startup_entries = vec![
        StartupEntry {
            name: "First".to_string(),
            command: "a.exe".to_string(),
            source: StartupSource::WindowsHkcuRun,
            enabled: true,
        },
        StartupEntry {
            name: "Second".to_string(),
            command: "b.exe".to_string(),
            source: StartupSource::WindowsHkcuRun,
            enabled: true,
        },
    ];
    state.handle_key(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE), None);
    assert_eq!(state.selected_startup, 1);
    state.handle_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE), None);
    assert_eq!(state.prompt, TuiPrompt::ConfirmStartupDisable);
    state.handle_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE), None);
    assert_eq!(state.prompt, TuiPrompt::None);

    // Restore without backups stays safe.
    state.latest_backup = None;
    state.handle_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::NONE), None);
    assert_eq!(state.prompt, TuiPrompt::None);

    let _ = fs::remove_dir_all(&dir);
}
