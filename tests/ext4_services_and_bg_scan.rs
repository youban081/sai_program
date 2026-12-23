use sai_program::config::Whitelist;
use sai_program::scanner::{scan_directory_with_progress, ScanOptions, ScanProgress};
use sai_program::services::parsers::{parse_sc_query, parse_systemctl_units};
use sai_program::services::{stop_service, ServiceError, ServiceState};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_temp_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("sai_program_ext4_{name}_{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn parses_windows_sc_query_services() {
    let sample = "\
SERVICE_NAME: Spooler
DISPLAY_NAME: Print Spooler
        TYPE               : 110  WIN32_OWN_PROCESS  (interactive)
        STATE              : 4  RUNNING

SERVICE_NAME: wuauserv
DISPLAY_NAME: Windows Update
        TYPE               : 20  WIN32_SHARE_PROCESS
        STATE              : 1  STOPPED
";
    let list = parse_sc_query(sample);
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].name, "Spooler");
    assert_eq!(list[0].display_name, "Print Spooler");
    assert_eq!(list[0].state, ServiceState::Running);
    assert_eq!(list[1].name, "wuauserv");
    assert_eq!(list[1].state, ServiceState::Stopped);
}

#[test]
fn parses_linux_systemctl_units() {
    let sample = "\
  cron.service    loaded active   running Regular background program processing daemon
● cups.service    loaded failed   failed  CUPS Scheduler
  bluetooth.service loaded inactive dead  Bluetooth service
";
    let list = parse_systemctl_units(sample);
    assert_eq!(list.len(), 3);
    assert_eq!(list[0].name, "cron.service");
    assert_eq!(list[0].state, ServiceState::Running);
    assert_eq!(list[1].name, "cups.service");
    assert_eq!(list[1].state, ServiceState::Stopped);
    assert_eq!(list[2].name, "bluetooth.service");
    assert_eq!(list[2].state, ServiceState::Stopped);
}

#[test]
fn stop_service_enforces_whitelist_and_confirmation() {
    let whitelist = Whitelist {
        startup_items: vec!["WinDefend".to_string()],
        ..Whitelist::default()
    };

    let err_wl = stop_service("WinDefend", &whitelist, true).unwrap_err();
    assert_eq!(err_wl, ServiceError::Whitelisted("WinDefend".to_string()));

    let err_confirm = stop_service("SomeDemoService", &whitelist, false).unwrap_err();
    assert_eq!(err_confirm, ServiceError::NotConfirmed);
}

#[test]
fn scanner_reports_progress_and_respects_cancellation() {
    let dir = unique_temp_dir("bg_progress");
    fs::write(dir.join("a.bin"), vec![0u8; 100]).unwrap();
    fs::write(dir.join("b.bin"), vec![0u8; 200]).unwrap();

    let progress = ScanProgress::new();
    let (res, canceled) = scan_directory_with_progress(&dir, &ScanOptions::default(), Some(&progress));
    assert!(!canceled);
    assert_eq!(res.entries.len(), 2);
    assert_eq!(progress.files(), 2);
    assert_eq!(progress.bytes(), 300);

    let cancel_progress = ScanProgress::new();
    cancel_progress.cancel();
    let (res2, canceled2) =
        scan_directory_with_progress(&dir, &ScanOptions::default(), Some(&cancel_progress));
    assert!(canceled2);
    assert!(res2.entries.is_empty());

    let _ = fs::remove_dir_all(&dir);
}
