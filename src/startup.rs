use crate::backup::{BackupError, BackupKind, BackupSnapshot, BackupStore};
use crate::config::Whitelist;
use crate::safety::is_startup_whitelisted;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartupSource {
    WindowsHkcuRun,
    LinuxAutostartDesktop(PathBuf),
}

/// Discovered auto-start entry for the current user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartupEntry {
    pub name: String,
    pub command: String,
    pub source: StartupSource,
    pub enabled: bool,
}

#[derive(Debug)]
pub enum StartupError {
    Whitelisted(String),
    Backup(BackupError),
    OsError(String),
    Unsupported(String),
}

impl std::fmt::Display for StartupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StartupError::Whitelisted(name) => {
                write!(f, "startup item '{name}' is protected by whitelist")
            }
            StartupError::Backup(err) => write!(f, "{err}"),
            StartupError::OsError(msg) => write!(f, "OS startup error: {msg}"),
            StartupError::Unsupported(msg) => write!(f, "unsupported: {msg}"),
        }
    }
}

impl std::error::Error for StartupError {}

impl From<BackupError> for StartupError {
    fn from(value: BackupError) -> Self {
        Self::Backup(value)
    }
}

/// Lists current-user startup items (read-only; no admin rights required).
pub fn list_startup_entries() -> Result<Vec<StartupEntry>, StartupError> {
    #[cfg(windows)]
    {
        windows_impl::list_hkcu_run()
    }
    #[cfg(target_os = "linux")]
    {
        linux_impl::list_autostart()
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        Ok(Vec::new())
    }
}

/// Disables a startup entry after verifying whitelist rules and saving a backup snapshot.
/// Returns the saved snapshot path on success.
pub fn disable_startup_entry(
    entry: &StartupEntry,
    whitelist: &Whitelist,
    backup_store: &BackupStore,
) -> Result<PathBuf, StartupError> {
    if is_startup_whitelisted(&entry.name, whitelist) {
        return Err(StartupError::Whitelisted(entry.name.clone()));
    }

    match &entry.source {
        #[cfg(windows)]
        StartupSource::WindowsHkcuRun => {
            let snapshot = BackupSnapshot::new(
                format!("Disable HKCU Run startup item '{}'", entry.name),
                BackupKind::WindowsRunEntry {
                    key_path: windows_impl::RUN_KEY_PATH.to_string(),
                    value_name: entry.name.clone(),
                    value_data: Some(entry.command.clone()),
                },
            );
            let backup_path = backup_store.save(&snapshot)?;
            windows_impl::delete_hkcu_run_value(&entry.name)?;
            Ok(backup_path)
        }
        #[cfg(target_os = "linux")]
        StartupSource::LinuxAutostartDesktop(path) => {
            let original = std::fs::read_to_string(path)
                .map_err(|e| StartupError::OsError(e.to_string()))?;
            let snapshot = BackupSnapshot::new(
                format!("Disable Linux autostart '{}'", entry.name),
                BackupKind::LinuxDesktopEntry {
                    file_path: path.clone(),
                    original_content: original.clone(),
                },
            );
            let backup_path = backup_store.save(&snapshot)?;
            let updated = linux_desktop_parse::set_hidden(&original, true);
            std::fs::write(path, updated).map_err(|e| StartupError::OsError(e.to_string()))?;
            Ok(backup_path)
        }
        #[allow(unreachable_patterns)]
        _ => Err(StartupError::Unsupported(
            "startup source not supported on this OS".to_string(),
        )),
    }
}

/// Restores a previously saved backup snapshot.
pub fn restore_backup(snapshot: &BackupSnapshot) -> Result<(), StartupError> {
    match &snapshot.kind {
        #[cfg(windows)]
        BackupKind::WindowsRunEntry {
            value_name,
            value_data: Some(data),
            ..
        } => windows_impl::set_hkcu_run_value(value_name, data),
        #[cfg(windows)]
        BackupKind::WindowsRunEntry {
            value_name,
            value_data: None,
            ..
        } => windows_impl::delete_hkcu_run_value(value_name),
        #[cfg(target_os = "linux")]
        BackupKind::LinuxDesktopEntry {
            file_path,
            original_content,
        } => std::fs::write(file_path, original_content)
            .map_err(|e| StartupError::OsError(e.to_string())),
        #[allow(unreachable_patterns)]
        _ => Err(StartupError::Unsupported(
            "backup kind not supported on this OS".to_string(),
        )),
    }
}

/// Pure parsers/mutators for Linux XDG `.desktop` autostart files.
/// Compiled on Linux and in tests so they can be verified on Windows too.
#[cfg(any(target_os = "linux", test))]
pub mod linux_desktop_parse {
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ParsedDesktop {
        pub name: String,
        pub exec: String,
        pub hidden: bool,
    }

    pub fn parse_desktop_entry(content: &str) -> Option<ParsedDesktop> {
        let mut name = None;
        let mut exec = None;
        let mut hidden = false;
        let mut in_section = false;

        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                in_section = trimmed == "[Desktop Entry]";
                continue;
            }
            if !in_section || trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if let Some(val) = trimmed.strip_prefix("Name=") {
                if name.is_none() {
                    name = Some(val.trim().to_string());
                }
            } else if let Some(val) = trimmed.strip_prefix("Exec=") {
                exec = Some(val.trim().to_string());
            } else if let Some(val) = trimmed.strip_prefix("Hidden=") {
                hidden = val.trim().eq_ignore_ascii_case("true");
            }
        }

        Some(ParsedDesktop {
            name: name?,
            exec: exec?,
            hidden,
        })
    }

    pub fn set_hidden(content: &str, hidden: bool) -> String {
        let target = format!("Hidden={}", if hidden { "true" } else { "false" });
        let mut found = false;
        let mut out: Vec<String> = content
            .lines()
            .map(|line| {
                if line.trim_start().starts_with("Hidden=") {
                    found = true;
                    target.clone()
                } else {
                    line.to_string()
                }
            })
            .collect();

        if !found {
            out.push(target);
        }
        format!("{}\n", out.join("\n"))
    }
}

#[cfg(windows)]
mod windows_impl {
    use super::{StartupEntry, StartupError, StartupSource};
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use windows_sys::Win32::Foundation::ERROR_NO_MORE_ITEMS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegEnumValueW, RegOpenKeyExW, RegSetValueExW,
        HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_EXPAND_SZ, REG_SZ,
    };

    pub const RUN_KEY_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

    fn to_wide(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    pub fn list_hkcu_run() -> Result<Vec<StartupEntry>, StartupError> {
        let subkey = to_wide(RUN_KEY_PATH);
        let mut hkey: HKEY = std::ptr::null_mut();
        let status = unsafe {
            RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey)
        };
        if status != 0 {
            return Err(StartupError::OsError(format!(
                "RegOpenKeyExW failed with code {status}"
            )));
        }

        let mut entries = Vec::new();
        let mut index = 0u32;

        loop {
            let mut name_buf = vec![0u16; 512];
            let mut name_len = name_buf.len() as u32;
            let mut value_type = 0u32;
            let mut data_buf = vec![0u8; 4096];
            let mut data_len = data_buf.len() as u32;

            let rc = unsafe {
                RegEnumValueW(
                    hkey,
                    index,
                    name_buf.as_mut_ptr(),
                    &mut name_len,
                    std::ptr::null(),
                    &mut value_type,
                    data_buf.as_mut_ptr(),
                    &mut data_len,
                )
            };

            if rc == ERROR_NO_MORE_ITEMS {
                break;
            }
            index += 1;
            if rc != 0 {
                continue;
            }

            let name = OsString::from_wide(&name_buf[..name_len as usize])
                .to_string_lossy()
                .into_owned();

            let command = if value_type == REG_SZ || value_type == REG_EXPAND_SZ {
                let u16_len = (data_len as usize) / 2;
                let mut wide = Vec::with_capacity(u16_len);
                for chunk in data_buf[..u16_len * 2].chunks_exact(2) {
                    wide.push(u16::from_le_bytes([chunk[0], chunk[1]]));
                }
                while wide.last() == Some(&0) {
                    wide.pop();
                }
                OsString::from_wide(&wide).to_string_lossy().into_owned()
            } else {
                String::new()
            };

            entries.push(StartupEntry {
                name,
                command,
                source: StartupSource::WindowsHkcuRun,
                enabled: true,
            });
        }

        unsafe {
            RegCloseKey(hkey);
        }
        Ok(entries)
    }

    pub fn set_hkcu_run_value(name: &str, data: &str) -> Result<(), StartupError> {
        let subkey = to_wide(RUN_KEY_PATH);
        let mut hkey: HKEY = std::ptr::null_mut();
        let status = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                subkey.as_ptr(),
                0,
                KEY_SET_VALUE,
                &mut hkey,
            )
        };
        if status != 0 {
            return Err(StartupError::OsError(format!(
                "RegOpenKeyExW (write) failed with code {status}"
            )));
        }

        let wide_name = to_wide(name);
        let wide_data = to_wide(data);
        let byte_len = (wide_data.len() * 2) as u32;
        let rc = unsafe {
            RegSetValueExW(
                hkey,
                wide_name.as_ptr(),
                0,
                REG_SZ,
                wide_data.as_ptr().cast::<u8>(),
                byte_len,
            )
        };
        unsafe {
            RegCloseKey(hkey);
        }
        if rc != 0 {
            return Err(StartupError::OsError(format!(
                "RegSetValueExW failed with code {rc}"
            )));
        }
        Ok(())
    }

    pub fn delete_hkcu_run_value(name: &str) -> Result<(), StartupError> {
        let subkey = to_wide(RUN_KEY_PATH);
        let mut hkey: HKEY = std::ptr::null_mut();
        let status = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                subkey.as_ptr(),
                0,
                KEY_SET_VALUE,
                &mut hkey,
            )
        };
        if status != 0 {
            return Err(StartupError::OsError(format!(
                "RegOpenKeyExW (write) failed with code {status}"
            )));
        }

        let wide_name = to_wide(name);
        let rc = unsafe { RegDeleteValueW(hkey, wide_name.as_ptr()) };
        unsafe {
            RegCloseKey(hkey);
        }
        if rc != 0 {
            return Err(StartupError::OsError(format!(
                "RegDeleteValueW failed with code {rc}"
            )));
        }
        Ok(())
    }
}

#[cfg(target_os = "linux")]
mod linux_impl {
    use super::{linux_desktop_parse, StartupEntry, StartupError, StartupSource};
    use std::fs;
    use std::path::PathBuf;

    fn autostart_dir() -> Option<PathBuf> {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .map(|dir| dir.join("autostart"))
    }

    pub fn list_autostart() -> Result<Vec<StartupEntry>, StartupError> {
        let Some(dir) = autostart_dir() else {
            return Ok(Vec::new());
        };
        if !dir.exists() {
            return Ok(Vec::new());
        }

        let mut entries = Vec::new();
        for item in fs::read_dir(&dir).map_err(|e| StartupError::OsError(e.to_string()))? {
            let Ok(item) = item else { continue };
            let path = item.path();
            if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            if let Ok(content) = fs::read_to_string(&path) {
                if let Some(parsed) = linux_desktop_parse::parse_desktop_entry(&content) {
                    entries.push(StartupEntry {
                        name: parsed.name,
                        command: parsed.exec,
                        source: StartupSource::LinuxAutostartDesktop(path),
                        enabled: !parsed.hidden,
                    });
                }
            }
        }
        Ok(entries)
    }
}

#[cfg(test)]
mod tests {
    use super::linux_desktop_parse::{parse_desktop_entry, set_hidden};

    #[test]
    fn parses_and_toggles_linux_desktop_entry() {
        let sample = "\
[Desktop Entry]
Type=Application
Name=Example App
Exec=/usr/bin/example --tray
Hidden=false
";
        let parsed = parse_desktop_entry(sample).unwrap();
        assert_eq!(parsed.name, "Example App");
        assert_eq!(parsed.exec, "/usr/bin/example --tray");
        assert!(!parsed.hidden);

        let disabled = set_hidden(sample, true);
        let parsed_disabled = parse_desktop_entry(&disabled).unwrap();
        assert!(parsed_disabled.hidden);

        let without_hidden = "[Desktop Entry]\nName=NoHidden\nExec=/bin/true\n";
        let added = set_hidden(without_hidden, true);
        assert!(parse_desktop_entry(&added).unwrap().hidden);
    }
}
