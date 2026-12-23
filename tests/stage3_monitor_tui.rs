use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use sai_program::config::AppConfig;
use sai_program::monitor::{
    diagnose_memory, MemoryPressure, ProcessSnapshot, SystemMonitor, SystemSnapshot,
};
use sai_program::safety::{CleanupCandidate, CleanupCategory, CleanupPlan, ExecutionMode};
use sai_program::tui::{render_frame, ActiveTab, AppState};
use std::path::PathBuf;

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

#[test]
fn monitor_returns_valid_system_snapshot() {
    let mut monitor = SystemMonitor::new().expect("failed to initialize SystemMonitor");
    let snap = monitor.refresh(5);
    assert!(snap.total_memory_bytes > 0);
    assert!(!snap.disks.is_empty());
    assert!(snap.top_processes.len() <= 5);
}

#[test]
fn diagnose_memory_reports_pressure_and_top_consumer() {
    let normal = SystemSnapshot {
        total_memory_bytes: 1000,
        used_memory_bytes: 400,
        top_processes: vec![ProcessSnapshot {
            pid: 42,
            name: "app.exe".to_string(),
            memory_bytes: 250,
            cpu_usage: 1.0,
        }],
        ..SystemSnapshot::default()
    };
    let d_norm = diagnose_memory(&normal);
    assert_eq!(d_norm.pressure, MemoryPressure::Normal);
    assert_eq!(d_norm.top_consumer_name.as_deref(), Some("app.exe"));

    let high = SystemSnapshot {
        total_memory_bytes: 1000,
        used_memory_bytes: 920,
        ..normal
    };
    let d_high = diagnose_memory(&high);
    assert_eq!(d_high.pressure, MemoryPressure::Critical);
}

#[test]
fn tui_state_switches_tabs_and_guards_delete_confirmation() {
    let mut state = AppState::new(AppConfig::default(), SystemSnapshot::default());
    assert_eq!(state.active_tab, ActiveTab::Monitor);

    state.handle_key(key(KeyCode::Tab), None);
    assert_eq!(state.active_tab, ActiveTab::Cleanup);

    // Seed a fake dry-run plan with a non-existent path; cancel must leave it untouched.
    state.pending_plan = Some(CleanupPlan {
        mode: ExecutionMode::DryRun,
        included: vec![CleanupCandidate {
            path: PathBuf::from("nonexistent_test_file.tmp"),
            size_bytes: 100,
            modified: None,
            category: CleanupCategory::Temp,
            is_dir: false,
        }],
        skipped_whitelist: Vec::new(),
    });

    state.handle_key(key(KeyCode::Char('d')), None);
    assert!(state.awaiting_delete_confirm);

    let confirm_frame = render_frame(&state, 80, 20);
    assert!(confirm_frame.iter().any(|l| l.contains("CONFIRM DELETE")));

    state.handle_key(key(KeyCode::Char('n')), None);
    assert!(!state.awaiting_delete_confirm);
    assert!(state.pending_plan.is_some());

    state.handle_key(key(KeyCode::Char('3')), None);
    assert_eq!(state.active_tab, ActiveTab::Whitelist);

    let wl_frame = render_frame(&state, 80, 20);
    assert!(wl_frame.iter().any(|l| l.contains("[3:Whitelist]")));

    state.handle_key(key(KeyCode::Char('q')), None);
    assert!(state.should_quit);
}

#[test]
fn tui_ignores_key_release_events() {
    let mut state = AppState::new(AppConfig::default(), SystemSnapshot::default());
    assert_eq!(state.active_tab, ActiveTab::Monitor);

    let press_right = KeyEvent::new_with_kind(
        KeyCode::Right,
        KeyModifiers::NONE,
        KeyEventKind::Press,
    );
    let release_right = KeyEvent::new_with_kind(
        KeyCode::Right,
        KeyModifiers::NONE,
        KeyEventKind::Release,
    );

    state.handle_key(press_right, None);
    assert_eq!(state.active_tab, ActiveTab::Cleanup);

    state.handle_key(release_right, None);
    assert_eq!(state.active_tab, ActiveTab::Cleanup);
}
