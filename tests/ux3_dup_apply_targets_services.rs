use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use sai_program::config::AppConfig;
use sai_program::duplicates::{keep_one_duplicate_candidates, DuplicateGroup, DuplicateReport};
use sai_program::monitor::SystemSnapshot;
use sai_program::services::{ServiceEntry, ServiceState};
use sai_program::tui::{render_frame, ActiveTab, AppState, LargeTarget, TuiPrompt};
use std::path::PathBuf;

fn k(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

#[test]
fn keep_one_duplicate_candidates_preserves_first_original() {
    let report = DuplicateReport {
        groups: vec![DuplicateGroup {
            size_bytes: 512,
            hash_hex: "deadbeef".to_string(),
            paths: vec![
                PathBuf::from("keep_first.bin"),
                PathBuf::from("copy_second.bin"),
                PathBuf::from("copy_third.bin"),
            ],
        }],
        reclaimable_bytes: 1024,
        hashed_files: 3,
        errors: Vec::new(),
    };

    let candidates = keep_one_duplicate_candidates(&report);
    assert_eq!(candidates.len(), 2);
    assert_eq!(candidates[0].path, PathBuf::from("copy_second.bin"));
    assert_eq!(candidates[1].path, PathBuf::from("copy_third.bin"));
}

#[test]
fn cleanup_tab_applies_duplicates_and_cycles_large_targets() {
    let mut state = AppState::new(AppConfig::default(), SystemSnapshot::default());
    state.active_tab = ActiveTab::Cleanup;

    assert_eq!(state.large_target, LargeTarget::Temp);
    state.handle_key(k(KeyCode::Char('f')), None);
    assert_eq!(state.large_target, LargeTarget::Downloads);
    state.handle_key(k(KeyCode::Char('f')), None);
    assert_eq!(state.large_target, LargeTarget::Home);
    state.handle_key(k(KeyCode::Char('f')), None);
    assert_eq!(state.large_target, LargeTarget::Temp);

    state.duplicate_report = Some(DuplicateReport {
        groups: vec![DuplicateGroup {
            size_bytes: 1024,
            hash_hex: "abcdef0123456789".to_string(),
            paths: vec![PathBuf::from("orig.dat"), PathBuf::from("dup.dat")],
        }],
        reclaimable_bytes: 1024,
        hashed_files: 2,
        errors: Vec::new(),
    });

    state.handle_key(k(KeyCode::Char('a')), None);
    assert!(state.duplicate_report.is_none());
    let plan = state.pending_plan.as_ref().unwrap();
    assert_eq!(plan.included.len(), 1);
    assert_eq!(plan.included[0].path, PathBuf::from("dup.dat"));
}

#[test]
fn services_tab_renders_navigates_and_guards_stop() {
    let mut state = AppState::new(AppConfig::default(), SystemSnapshot::default());
    state.services = vec![
        ServiceEntry {
            name: "Spooler".to_string(),
            display_name: "Print Spooler".to_string(),
            state: ServiceState::Running,
        },
        ServiceEntry {
            name: "DemoSvc".to_string(),
            display_name: "Demo Background Service".to_string(),
            state: ServiceState::Stopped,
        },
    ];

    state.handle_key(k(KeyCode::Char('5')), None);
    assert_eq!(state.active_tab, ActiveTab::Services);
    state.handle_key(k(KeyCode::Char('j')), None);
    assert_eq!(state.selected_service, 1);

    let frame = render_frame(&state, 100, 24);
    assert!(frame.iter().any(|l| l.contains("[5:Services]")));
    assert!(frame.iter().any(|l| l.contains("> [OFF] DemoSvc")));

    state.handle_key(k(KeyCode::Char('x')), None);
    assert_eq!(state.prompt, TuiPrompt::ConfirmServiceStop);
    state.handle_key(k(KeyCode::Char('n')), None);
    assert_eq!(state.prompt, TuiPrompt::None);
}
