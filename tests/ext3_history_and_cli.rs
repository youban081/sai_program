use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use sai_program::backup::{BackupKind, BackupSnapshot};
use sai_program::cli::{parse_cli_args, CliCommand};
use sai_program::config::AppConfig;
use sai_program::history::{append_log, read_recent_logs, ActionLogEntry};
use sai_program::monitor::SystemSnapshot;
use sai_program::tui::{render_frame, ActiveTab, AppState, TuiPrompt};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn s(vals: &[&str]) -> Vec<String> {
    vals.iter().map(|v| v.to_string()).collect()
}

fn unique_temp_file(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("sai_program_ext3_{name}_{nanos}.jsonl"))
}

#[test]
fn history_log_appends_and_reads_newest_first() {
    let path = unique_temp_file("history");
    append_log(&path, &ActionLogEntry::new("cleanup", "first")).unwrap();
    append_log(&path, &ActionLogEntry::new("restore_backup", "second")).unwrap();
    append_log(&path, &ActionLogEntry::new("cleanup", "third")).unwrap();

    let recent = read_recent_logs(&path, 2).unwrap();
    assert_eq!(recent.len(), 2);
    assert_eq!(recent[0].detail, "third");
    assert_eq!(recent[1].detail, "second");

    let _ = fs::remove_file(&path);
}

#[test]
fn cli_parser_handles_subcommands_and_errors() {
    assert_eq!(parse_cli_args(&[]).unwrap(), CliCommand::Tui);
    assert_eq!(parse_cli_args(&s(&["--help"])).unwrap(), CliCommand::Help);
    assert_eq!(parse_cli_args(&s(&["--version"])).unwrap(), CliCommand::Version);
    assert_eq!(parse_cli_args(&s(&["-V"])).unwrap(), CliCommand::Version);
    assert_eq!(
        parse_cli_args(&s(&["--summary", "--json"])).unwrap(),
        CliCommand::Summary { json: true }
    );
    assert_eq!(
        parse_cli_args(&s(&["--scan", "--include-cache", "--json"])).unwrap(),
        CliCommand::Scan {
            include_cache: true,
            json: true
        }
    );
    assert_eq!(
        parse_cli_args(&s(&["--presets"])).unwrap(),
        CliCommand::Presets { json: false }
    );
    assert_eq!(
        parse_cli_args(&s(&["--duplicates", "some_dir", "--min-bytes", "4096", "--json"]))
            .unwrap(),
        CliCommand::Duplicates {
            dir: PathBuf::from("some_dir"),
            min_bytes: 4096,
            json: true
        }
    );
    assert_eq!(
        parse_cli_args(&s(&["--large", "root", "--min-mb", "50", "--limit", "5"])).unwrap(),
        CliCommand::Large {
            dir: PathBuf::from("root"),
            min_mb: 50,
            limit: 5,
            json: false
        }
    );
    assert!(parse_cli_args(&s(&["--duplicates"])).is_err());
    assert!(parse_cli_args(&s(&["--bogus"])).is_err());
}

#[test]
fn startup_tab_selects_backup_history_entry_before_restore() {
    let mut state = AppState::new(AppConfig::default(), SystemSnapshot::default());
    state.active_tab = ActiveTab::Startup;
    state.backups = vec![
        (
            PathBuf::from("b1.json"),
            BackupSnapshot::new(
                "Newest backup",
                BackupKind::WindowsRunEntry {
                    key_path: "Run".to_string(),
                    value_name: "App1".to_string(),
                    value_data: Some("a.exe".to_string()),
                },
            ),
        ),
        (
            PathBuf::from("b2.json"),
            BackupSnapshot::new(
                "Older backup",
                BackupKind::WindowsRunEntry {
                    key_path: "Run".to_string(),
                    value_name: "App2".to_string(),
                    value_data: Some("b.exe".to_string()),
                },
            ),
        ),
    ];

    state.handle_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::NONE), None);
    assert_eq!(state.prompt, TuiPrompt::SelectBackupRestore);
    state.handle_key(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE), None);
    assert_eq!(state.selected_backup, 1);

    let frame = render_frame(&state, 90, 24);
    assert!(frame.iter().any(|l| l.contains("[2/2] Older backup")));

    state.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE), None);
    assert_eq!(state.prompt, TuiPrompt::None);
}
