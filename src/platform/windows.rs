use super::push_unique_existing;
use std::ffi::c_void;
use std::mem::size_of;
use std::path::PathBuf;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::Security::{
    GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

pub fn is_elevated() -> bool {
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }

        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut return_length: u32 = 0;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            (&mut elevation as *mut TOKEN_ELEVATION).cast::<c_void>(),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut return_length,
        );

        CloseHandle(token);
        ok != 0 && elevation.TokenIsElevated != 0
    }
}

pub fn temp_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for key in ["TEMP", "TMP"] {
        if let Some(val) = std::env::var_os(key) {
            push_unique_existing(&mut dirs, PathBuf::from(val));
        }
    }
    push_unique_existing(&mut dirs, std::env::temp_dir());
    dirs
}

pub fn default_cache_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
        let base = PathBuf::from(local_app_data);
        push_unique_existing(&mut dirs, base.join("Temp"));
        push_unique_existing(&mut dirs, base.join("Microsoft").join("Windows").join("Explorer"));
    }
    dirs
}
