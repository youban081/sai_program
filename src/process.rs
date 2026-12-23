use crate::config::Whitelist;
use crate::safety::is_process_whitelisted;

/// Portable process priority levels for temporary tuning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessPriority {
    Low,
    Normal,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessError {
    Whitelisted(String),
    NotConfirmed,
    OsError(String),
    Unsupported(String),
}

impl std::fmt::Display for ProcessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProcessError::Whitelisted(name) => {
                write!(f, "process '{name}' is protected by whitelist")
            }
            ProcessError::NotConfirmed => {
                write!(f, "process action requires explicit confirmation")
            }
            ProcessError::OsError(msg) => write!(f, "OS process error: {msg}"),
            ProcessError::Unsupported(msg) => write!(f, "unsupported on this platform: {msg}"),
        }
    }
}

impl std::error::Error for ProcessError {}

/// Terminates a process after checking whitelist and explicit confirmation.
pub fn terminate_process(
    pid: u32,
    process_name: &str,
    whitelist: &Whitelist,
    confirmed: bool,
) -> Result<(), ProcessError> {
    if is_process_whitelisted(process_name, whitelist) {
        return Err(ProcessError::Whitelisted(process_name.to_string()));
    }
    if !confirmed {
        return Err(ProcessError::NotConfirmed);
    }
    os_terminate_process(pid)
}

/// Adjusts a process priority after checking whitelist and explicit confirmation.
pub fn set_process_priority(
    pid: u32,
    process_name: &str,
    priority: ProcessPriority,
    whitelist: &Whitelist,
    confirmed: bool,
) -> Result<(), ProcessError> {
    if is_process_whitelisted(process_name, whitelist) {
        return Err(ProcessError::Whitelisted(process_name.to_string()));
    }
    if !confirmed {
        return Err(ProcessError::NotConfirmed);
    }
    os_set_process_priority(pid, priority)
}

#[cfg(windows)]
fn os_terminate_process(pid: u32) -> Result<(), ProcessError> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};

    unsafe {
        let handle = OpenProcess(PROCESS_TERMINATE, 0, pid);
        if handle.is_null() {
            return Err(ProcessError::OsError(format!(
                "OpenProcess failed for pid {pid}"
            )));
        }
        let ok = TerminateProcess(handle, 1);
        CloseHandle(handle);
        if ok == 0 {
            return Err(ProcessError::OsError(format!(
                "TerminateProcess failed for pid {pid}"
            )));
        }
        Ok(())
    }
}

#[cfg(windows)]
fn os_set_process_priority(pid: u32, priority: ProcessPriority) -> Result<(), ProcessError> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, SetPriorityClass, HIGH_PRIORITY_CLASS, IDLE_PRIORITY_CLASS,
        NORMAL_PRIORITY_CLASS, PROCESS_SET_INFORMATION,
    };

    let class = match priority {
        ProcessPriority::Low => IDLE_PRIORITY_CLASS,
        ProcessPriority::Normal => NORMAL_PRIORITY_CLASS,
        ProcessPriority::High => HIGH_PRIORITY_CLASS,
    };

    unsafe {
        let handle = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
        if handle.is_null() {
            return Err(ProcessError::OsError(format!(
                "OpenProcess failed for pid {pid}"
            )));
        }
        let ok = SetPriorityClass(handle, class);
        CloseHandle(handle);
        if ok == 0 {
            return Err(ProcessError::OsError(format!(
                "SetPriorityClass failed for pid {pid}"
            )));
        }
        Ok(())
    }
}

#[cfg(target_os = "linux")]
fn os_terminate_process(pid: u32) -> Result<(), ProcessError> {
    let status = std::process::Command::new("kill")
        .arg("-TERM")
        .arg(pid.to_string())
        .status()
        .map_err(|e| ProcessError::OsError(e.to_string()))?;
    if status.success() {
        Ok(())
    } else {
        Err(ProcessError::OsError(format!("kill -TERM {pid} exited with {status}")))
    }
}

#[cfg(target_os = "linux")]
fn os_set_process_priority(pid: u32, priority: ProcessPriority) -> Result<(), ProcessError> {
    let niceness = match priority {
        ProcessPriority::Low => "10",
        ProcessPriority::Normal => "0",
        ProcessPriority::High => "-5",
    };
    let status = std::process::Command::new("renice")
        .arg("-n")
        .arg(niceness)
        .arg("-p")
        .arg(pid.to_string())
        .status()
        .map_err(|e| ProcessError::OsError(e.to_string()))?;
    if status.success() {
        Ok(())
    } else {
        Err(ProcessError::OsError(format!("renice exited with {status}")))
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
fn os_terminate_process(_pid: u32) -> Result<(), ProcessError> {
    Err(ProcessError::Unsupported("terminate_process".to_string()))
}

#[cfg(not(any(windows, target_os = "linux")))]
fn os_set_process_priority(_pid: u32, _priority: ProcessPriority) -> Result<(), ProcessError> {
    Err(ProcessError::Unsupported("set_process_priority".to_string()))
}
