use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Deletion safety strategy chosen by the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteStrategy {
    /// Move items to a recoverable trash/quarantine location (recommended default).
    Trash,
    /// Permanently remove files/directories from disk.
    Permanent,
}

impl DeleteStrategy {
    pub fn toggle(self) -> Self {
        match self {
            DeleteStrategy::Trash => DeleteStrategy::Permanent,
            DeleteStrategy::Permanent => DeleteStrategy::Trash,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            DeleteStrategy::Trash => "TRASH (recoverable)",
            DeleteStrategy::Permanent => "PERMANENT",
        }
    }
}

/// Returns the default trash/quarantine directory for the current OS.
pub fn default_trash_dir() -> Option<PathBuf> {
    #[cfg(target_os = "linux")]
    {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share"))
            })
            .map(|dir| dir.join("Trash"))
    }
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|dir| dir.join("sai_program").join("trash"))
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    {
        None
    }
}

/// Moves `path` into the OS trash (XDG Trash on Linux, app quarantine folder on Windows)
/// using only `std::fs` (zero shell calls, zero extra crates).
pub fn move_to_trash(path: &Path) -> io::Result<PathBuf> {
    let base = default_trash_dir()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "trash directory unavailable"))?;
    move_to_trash_in(path, &base)
}

/// Moves `path` into a caller-supplied trash root directory (useful for tests).
pub fn move_to_trash_in(path: &Path, trash_root: &Path) -> io::Result<PathBuf> {
    let files_dir = trash_root.join("files");
    let info_dir = trash_root.join("info");
    fs::create_dir_all(&files_dir)?;
    fs::create_dir_all(&info_dir)?;

    let file_name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no file name"))?
        .to_string_lossy();

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();

    let mut dest_name = file_name.to_string();
    let mut dest_path = files_dir.join(&dest_name);
    if dest_path.exists() {
        dest_name = format!("{stamp}_{file_name}");
        dest_path = files_dir.join(&dest_name);
    }

    // Write XDG-compatible .trashinfo metadata before moving so original path is always recoverable.
    let info_path = info_dir.join(format!("{dest_name}.trashinfo"));
    let info_body = format!(
        "[Trash Info]\nPath={}\nDeletionEpoch={}\n",
        path.display(),
        stamp / 1_000_000_000
    );
    fs::write(&info_path, info_body)?;

    match fs::rename(path, &dest_path) {
        Ok(()) => Ok(dest_path),
        Err(_) => {
            // Cross-device fallback: copy then remove original.
            if path.is_dir() {
                let _ = fs::remove_file(&info_path);
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "cross-device directory trash move is unsupported",
                ));
            }
            fs::copy(path, &dest_path)?;
            fs::remove_file(path)?;
            Ok(dest_path)
        }
    }
}
