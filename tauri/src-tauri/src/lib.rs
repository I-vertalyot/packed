/// Packed as a native app: the web app runs in the system web view,
/// Rust adds opening links outside, the save dialog and writing files.
mod icloud;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_process::init())
        .setup(|_app| {
            // one-click updates on Windows, macOS and Linux (signed, from GitHub Releases)
            #[cfg(desktop)]
            _app.handle().plugin(tauri_plugin_updater::Builder::new().build())?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            icloud::icloud_status,
            icloud::icloud_read,
            icloud::icloud_write
        ])
        .run(tauri::generate_context!())
        .expect("error while running Packed");
}
