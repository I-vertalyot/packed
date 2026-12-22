//! iCloud Drive sync: Packed keeps one file, `iCloud Drive/Packed/packed-sync.json`,
//! and iCloud copies it between the user's Macs. No Apple developer account needed.
use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

const FILE: &str = "packed-sync.json";

fn sync_dir() -> Option<PathBuf> {
    // for testing on other systems: PACKED_SYNC_DIR=/some/folder
    if let Ok(d) = std::env::var("PACKED_SYNC_DIR") {
        if !d.is_empty() {
            return Some(PathBuf::from(d));
        }
    }
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").ok()?;
        let base = PathBuf::from(home).join("Library/Mobile Documents/com~apple~CloudDocs");
        if base.is_dir() {
            return Some(base.join("Packed"));
        }
    }
    None
}

/// Is iCloud Drive there? Returns the folder Packed uses, or null.
#[tauri::command]
pub fn icloud_status() -> Option<String> {
    sync_dir().map(|d| d.to_string_lossy().into_owned())
}

/// Reads the shared file. None = no file yet. Err("downloading") = iCloud is still fetching it.
#[tauri::command]
pub fn icloud_read() -> Result<Option<String>, String> {
    let dir = sync_dir().ok_or("no-icloud")?;
    let f = dir.join(FILE);
    if f.exists() {
        return fs::read_to_string(&f).map(Some).map_err(|e| e.to_string());
    }
    // with "Optimise Mac Storage" iCloud may keep only a placeholder: ask it to download
    let placeholder = dir.join(format!(".{FILE}.icloud"));
    if placeholder.exists() {
        #[cfg(target_os = "macos")]
        let _ = std::process::Command::new("brctl").arg("download").arg(&f).spawn();
        return Err("downloading".into());
    }
    Ok(None)
}

/// Writes the shared file (atomically). `backup` keeps the other side of a conflict as its own file.
#[tauri::command]
pub fn icloud_write(data: String, backup: Option<String>) -> Result<(), String> {
    let dir = sync_dir().ok_or("no-icloud")?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    if let Some(b) = backup {
        let t = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        fs::write(dir.join(format!("packed-conflict-{t}.json")), b).map_err(|e| e.to_string())?;
    }
    let tmp = dir.join(".packed-sync.tmp");
    fs::write(&tmp, data).map_err(|e| e.to_string())?;
    fs::rename(&tmp, dir.join(FILE)).map_err(|e| e.to_string())
}
