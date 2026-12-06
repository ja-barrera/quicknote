mod infrastructure;

use infrastructure::desktop::{shortcut_manager, tray_manager, window_manager};
use tauri::{AppHandle, WindowEvent};

#[tauri::command]
fn hide_capture_window(app: AppHandle) -> Result<(), String> {
    window_manager::hide(&app)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            shortcut_manager::register(app)?;
            tray_manager::register(app)?;
            println!("[QuickNote] Application initialized");
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    if let Err(error) = window.hide() {
                        eprintln!("[QuickNote] Close error: {error}");
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![hide_capture_window])
        .run(tauri::generate_context!())
        .expect("Error while running QuickNote");
}
