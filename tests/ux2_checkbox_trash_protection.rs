use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use sai_program::config::{AppConfig, Whitelist};
use sai_program::monitor::SystemSnapshot;
use sai_program::safety::{
    is_process_whitelisted, is_system_protected_process, CleanupCandidate, CleanupCategory,
    CleanupPlan, ExecutionMode,
};
use sai_program::trash::{move_to_trash_in, DeleteStrategy};
use sai_program::tui::{render_frame, ActiveTab, AppState};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn k(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn unique_temp_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("sai_program_ux2_{name}_{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn built_in_protected_processes_are_always_guarded() {
    let empty_wl = Whitelist::default();
    if cfg!(windows) {
        assert!(is_system_protected_process("explorer.exe"));
        assert!(is_process_whitelisted("Explorer.EXE", &empty_wl));
        assert!(is_process_whitelisted("lsass.exe", &empty_wl));
    } else if cfg!(target_os = "linux") {
        assert!(is_system_protected_process("systemd"));
        assert!(is_process_whitelisted("systemd", &empty_wl));
    }
    assert!(!is_system_protected_process("totally_random_demo_app"));
}

#[test]
fn move_to_trash_in_creates_files_and_trashinfo_metadata() {
    let dir = unique_temp_dir("trash_move");
    let trash_root = dir.join("trash");
    let file_path = dir.join("sample.tmp");
    fs::write(&file_path, b"recoverable").unwrap();

    let moved = move_to_trash_in(&file_path, &trash_root).unwrap();
    assert!(!file_path.exists());
    assert!(moved.exists());
    assert_eq!(fs::read(&moved).unwrap(), b"recoverable");

    let info_file = trash_root.join("info").join("sample.tmp.trashinfo");
    assert!(info_file.exists());
    let info_text = fs::read_to_string(&info_file).unwrap();
    assert!(info_text.contains("[Trash Info]"));
    assert!(info_text.contains("sample.tmp"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn cleanup_tab_checkbox_selection_and_strategy_toggle() {
    let mut state = AppState::new(AppConfig::default(), SystemSnapshot::default());
    state.active_tab = ActiveTab::Cleanup;
    assert_eq!(state.delete_strategy, DeleteStrategy::Trash);

    state.handle_key(k(KeyCode::Char('t')), None);
    assert_eq!(state.delete_strategy, DeleteStrategy::Permanent);
    state.handle_key(k(KeyCode::Char('t')), None);
    assert_eq!(state.delete_strategy, DeleteStrategy::Trash);

    state.pending_plan = Some(CleanupPlan {
        mode: ExecutionMode::DryRun,
        included: vec![
            CleanupCandidate {
                path: PathBuf::from("a.tmp"),
                size_bytes: 100,
                modified: None,
                category: CleanupCategory::Temp,
                is_dir: false,
            },
            CleanupCandidate {
                path: PathBuf::from("b.tmp"),
                size_bytes: 400,
                modified: None,
                category: CleanupCategory::Temp,
                is_dir: false,
            },
        ],
        skipped_whitelist: Vec::new(),
    });

    assert_eq!(state.selected_cleanup_stats(), (2, 500));
    state.handle_key(k(KeyCode::Char(' ')), None);
    assert_eq!(state.selected_cleanup_stats(), (1, 400));

    let frame = render_frame(&state, 90, 24);
    assert!(frame.iter().any(|l| l.contains("Selected: 1/2 (400 B)")));
    assert!(frame.iter().any(|l| l.contains("> [ ]")));
    assert!(frame.iter().any(|l| l.contains("[x]")));
}
