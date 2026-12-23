use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use sai_program::config::{AppConfig, Whitelist};
use sai_program::monitor::{ProcessSnapshot, SystemSnapshot};
use sai_program::tui::{render_frame, ActiveTab, AppState, TuiPrompt, WhitelistSection};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn k(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn unique_temp_config(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("sai_program_ext1_{name}_{nanos}.json"))
}

#[test]
fn monitor_tab_selects_process_and_guards_terminate_and_priority() {
    let snap = SystemSnapshot {
        total_memory_bytes: 1000,
        used_memory_bytes: 500,
        top_processes: vec![
            ProcessSnapshot {
                pid: 101,
                name: "explorer.exe".to_string(),
                memory_bytes: 300,
                cpu_usage: 1.0,
            },
            ProcessSnapshot {
                pid: 202,
                name: "demo_worker.exe".to_string(),
                memory_bytes: 200,
                cpu_usage: 2.0,
            },
        ],
        ..SystemSnapshot::default()
    };
    let config = AppConfig {
        whitelist: Whitelist {
            processes: vec!["explorer.exe".to_string()],
            ..Whitelist::default()
        },
        ..AppConfig::default()
    };
    let mut state = AppState::new(config, snap);

    // Attempting to terminate whitelisted process must fail safely even on 'y'.
    state.handle_key(k(KeyCode::Char('x')), None);
    assert_eq!(state.prompt, TuiPrompt::ConfirmProcessTerminate);
    let term_frame = render_frame(&state, 80, 24);
    assert!(term_frame.iter().any(|l| l.contains("TERMINATE 'explorer.exe")));
    state.handle_key(k(KeyCode::Char('y')), None);
    assert_eq!(state.prompt, TuiPrompt::None);
    assert!(state.monitor_note.contains("protected by whitelist"));

    // Move selection down to second process and test priority prompt cancel.
    state.handle_key(k(KeyCode::Char('j')), None);
    assert_eq!(state.selected_process, 1);
    state.handle_key(k(KeyCode::Char('p')), None);
    assert_eq!(state.prompt, TuiPrompt::SelectProcessPriority);
    let prio_frame = render_frame(&state, 80, 24);
    assert!(prio_frame.iter().any(|l| l.contains("PRIORITY for 'demo_worker.exe'")));
    state.handle_key(k(KeyCode::Esc), None);
    assert_eq!(state.prompt, TuiPrompt::None);
}

#[test]
fn whitelist_tab_switches_sections_adds_deletes_and_persists_json() {
    let cfg_path = unique_temp_config("wl_persist");
    let mut state = AppState::new(AppConfig::default(), SystemSnapshot::default());
    state.config_path = Some(cfg_path.clone());

    state.handle_key(k(KeyCode::Char('3')), None);
    assert_eq!(state.active_tab, ActiveTab::Whitelist);
    assert_eq!(state.whitelist_section, WhitelistSection::Paths);

    // Switch Paths -> FileNames -> Processes.
    state.handle_key(k(KeyCode::Char('w')), None);
    assert_eq!(state.whitelist_section, WhitelistSection::FileNames);
    state.handle_key(k(KeyCode::Char('w')), None);
    assert_eq!(state.whitelist_section, WhitelistSection::Processes);

    // Add "code.exe" via inline input prompt.
    state.handle_key(k(KeyCode::Char('a')), None);
    assert_eq!(state.prompt, TuiPrompt::WhitelistAdd);
    for ch in "code.exe".chars() {
        state.handle_key(k(KeyCode::Char(ch)), None);
    }
    state.handle_key(k(KeyCode::Enter), None);
    assert_eq!(state.prompt, TuiPrompt::None);
    assert_eq!(state.config.whitelist.processes, vec!["code.exe".to_string()]);

    let saved = AppConfig::load_from_file(&cfg_path).unwrap();
    assert_eq!(saved.whitelist.processes, vec!["code.exe".to_string()]);

    let wl_frame = render_frame(&state, 80, 24);
    assert!(wl_frame.iter().any(|l| l.contains("> code.exe")));

    // Delete selected item and verify persistence.
    state.handle_key(k(KeyCode::Char('d')), None);
    assert!(state.config.whitelist.processes.is_empty());
    let reloaded = AppConfig::load_from_file(&cfg_path).unwrap();
    assert!(reloaded.whitelist.processes.is_empty());

    let _ = fs::remove_file(&cfg_path);
}
