use sai_program::backup::{BackupKind, BackupSnapshot, BackupStore};
use sai_program::config::Whitelist;
use sai_program::process::{set_process_priority, terminate_process, ProcessError, ProcessPriority};
use sai_program::startup::{disable_startup_entry, list_startup_entries, StartupEntry, StartupSource};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_temp_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("sai_program_s4_{name}_{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn backup_store_round_trips_and_lists_snapshots() {
    let dir = unique_temp_dir("backup_store");
    let store = BackupStore::new(dir.clone());

    let snap = BackupSnapshot::new(
        "Test HKCU Run backup",
        BackupKind::WindowsRunEntry {
            key_path: r"Software\Microsoft\Windows\CurrentVersion\Run".to_string(),
            value_name: "DemoApp".to_string(),
            value_data: Some(r"C:\Demo\app.exe".to_string()),
        },
    );

    let saved_path = store.save(&snap).unwrap();
    assert!(saved_path.exists());

    let loaded = BackupStore::load(&saved_path).unwrap();
    assert_eq!(loaded, snap);

    let listed = store.list().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].1.id, snap.id);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn process_controls_enforce_whitelist_and_confirmation() {
    let whitelist = Whitelist {
        processes: vec!["explorer.exe".to_string()],
        ..Whitelist::default()
    };

    let err_wl = terminate_process(999_999, "explorer.exe", &whitelist, true).unwrap_err();
    assert_eq!(err_wl, ProcessError::Whitelisted("explorer.exe".to_string()));

    let err_confirm = terminate_process(999_999, "dummy.exe", &whitelist, false).unwrap_err();
    assert_eq!(err_confirm, ProcessError::NotConfirmed);

    let err_prio = set_process_priority(
        999_999,
        "dummy.exe",
        ProcessPriority::Low,
        &whitelist,
        false,
    )
    .unwrap_err();
    assert_eq!(err_prio, ProcessError::NotConfirmed);
}

#[test]
fn startup_list_succeeds_read_only_and_disable_respects_whitelist() {
    // Read-only listing must succeed without elevated rights.
    let _entries = list_startup_entries().unwrap();

    let dir = unique_temp_dir("startup_whitelist");
    let store = BackupStore::new(dir.clone());
    let whitelist = Whitelist {
        startup_items: vec!["SecurityHealth".to_string()],
        ..Whitelist::default()
    };

    let protected = StartupEntry {
        name: "SecurityHealth".to_string(),
        command: r"C:\Windows\System32\SecurityHealthSystray.exe".to_string(),
        source: StartupSource::WindowsHkcuRun,
        enabled: true,
    };

    let err = disable_startup_entry(&protected, &whitelist, &store).unwrap_err();
    assert!(err.to_string().contains("protected by whitelist"));
    assert!(store.list().unwrap().is_empty());

    let _ = fs::remove_dir_all(&dir);
}
