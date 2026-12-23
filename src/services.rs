use crate::config::Whitelist;
use crate::safety::is_startup_whitelisted;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceState {
    Running,
    Stopped,
    Unknown,
}

/// Discovered OS background service entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceEntry {
    pub name: String,
    pub display_name: String,
    pub state: ServiceState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceError {
    Whitelisted(String),
    NotConfirmed,
    OsError(String),
    Unsupported(String),
}

impl std::fmt::Display for ServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServiceError::Whitelisted(name) => {
                write!(f, "service '{name}' is protected by whitelist")
            }
            ServiceError::NotConfirmed => {
                write!(f, "service action requires explicit confirmation")
            }
            ServiceError::OsError(msg) => write!(f, "OS service error: {msg}"),
            ServiceError::Unsupported(msg) => write!(f, "unsupported: {msg}"),
        }
    }
}

impl std::error::Error for ServiceError {}

/// Lists system services (read-only).
pub fn list_services() -> Result<Vec<ServiceEntry>, ServiceError> {
    #[cfg(windows)]
    {
        let output = std::process::Command::new("sc")
            .args(["query", "type=", "service", "state=", "all"])
            .output()
            .map_err(|e| ServiceError::OsError(e.to_string()))?;
        if !output.status.success() {
            return Err(ServiceError::OsError(format!(
                "sc query exited with {}",
                output.status
            )));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        Ok(parsers::parse_sc_query(&text))
    }
    #[cfg(target_os = "linux")]
    {
        let output = std::process::Command::new("systemctl")
            .args(["list-units", "--type=service", "--all", "--no-pager", "--no-legend"])
            .output()
            .map_err(|e| ServiceError::OsError(e.to_string()))?;
        if !output.status.success() {
            return Err(ServiceError::OsError(format!(
                "systemctl exited with {}",
                output.status
            )));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        Ok(parsers::parse_systemctl_units(&text))
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        Ok(Vec::new())
    }
}

/// Stops a service after checking whitelist protection and explicit confirmation.
pub fn stop_service(
    name: &str,
    whitelist: &Whitelist,
    confirmed: bool,
) -> Result<(), ServiceError> {
    if is_startup_whitelisted(name, whitelist) {
        return Err(ServiceError::Whitelisted(name.to_string()));
    }
    if !confirmed {
        return Err(ServiceError::NotConfirmed);
    }

    #[cfg(windows)]
    {
        let status = std::process::Command::new("sc")
            .args(["stop", name])
            .status()
            .map_err(|e| ServiceError::OsError(e.to_string()))?;
        if status.success() {
            Ok(())
        } else {
            Err(ServiceError::OsError(format!("sc stop exited with {status}")))
        }
    }
    #[cfg(target_os = "linux")]
    {
        let status = std::process::Command::new("systemctl")
            .args(["stop", name])
            .status()
            .map_err(|e| ServiceError::OsError(e.to_string()))?;
        if status.success() {
            Ok(())
        } else {
            Err(ServiceError::OsError(format!(
                "systemctl stop exited with {status}"
            )))
        }
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        Err(ServiceError::Unsupported("stop_service".to_string()))
    }
}

/// Pure parsers for `sc query` (Windows) and `systemctl list-units` (Linux).
pub mod parsers {
    use super::{ServiceEntry, ServiceState};

    /// Parses output from `sc query type= service state= all`.
    pub fn parse_sc_query(output: &str) -> Vec<ServiceEntry> {
        let mut entries = Vec::new();
        let mut name: Option<String> = None;
        let mut display_name: Option<String> = None;
        let mut state = ServiceState::Unknown;

        let flush = |entries: &mut Vec<ServiceEntry>,
                     name: &mut Option<String>,
                     display_name: &mut Option<String>,
                     state: &mut ServiceState| {
            if let Some(svc_name) = name.take() {
                entries.push(ServiceEntry {
                    display_name: display_name.take().unwrap_or_else(|| svc_name.clone()),
                    name: svc_name,
                    state: *state,
                });
            }
            *display_name = None;
            *state = ServiceState::Unknown;
        };

        for line in output.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("SERVICE_NAME:") {
                flush(&mut entries, &mut name, &mut display_name, &mut state);
                name = Some(rest.trim().to_string());
            } else if let Some(rest) = trimmed.strip_prefix("DISPLAY_NAME:") {
                display_name = Some(rest.trim().to_string());
            } else if trimmed.starts_with("STATE") {
                if trimmed.contains("RUNNING") {
                    state = ServiceState::Running;
                } else if trimmed.contains("STOPPED") {
                    state = ServiceState::Stopped;
                } else {
                    state = ServiceState::Unknown;
                }
            }
        }
        flush(&mut entries, &mut name, &mut display_name, &mut state);
        entries
    }

    /// Parses output from `systemctl list-units --type=service --all --no-pager --no-legend`.
    pub fn parse_systemctl_units(output: &str) -> Vec<ServiceEntry> {
        let mut entries = Vec::new();
        for line in output.lines() {
            let trimmed = line.trim().trim_start_matches('●').trim();
            if trimmed.is_empty() {
                continue;
            }
            let mut cols = trimmed.split_whitespace();
            let Some(unit) = cols.next() else { continue };
            let _load = cols.next();
            let active = cols.next().unwrap_or("");
            let _sub = cols.next();
            let desc: String = cols.collect::<Vec<&str>>().join(" ");

            let state = match active {
                "active" => ServiceState::Running,
                "inactive" | "failed" => ServiceState::Stopped,
                _ => ServiceState::Unknown,
            };

            entries.push(ServiceEntry {
                name: unit.to_string(),
                display_name: if desc.is_empty() {
                    unit.to_string()
                } else {
                    desc
                },
                state,
            });
        }
        entries
    }
}
