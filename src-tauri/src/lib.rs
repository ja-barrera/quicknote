mod domain;
mod infrastructure;

use infrastructure::desktop::{clipboard_manager, screen_manager, selection_manager, shortcut_manager, tray_manager, window_manager};
use infrastructure::persistence::{inbox, workspace, knowledge};
use tauri::{AppHandle, Manager, WindowEvent};

#[tauri::command]
fn hide_capture_window(app: AppHandle) -> Result<(), String> {
    window_manager::hide(&app)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            shortcut_manager::register(app)?;
            tray_manager::register(app)?;
            println!("[QuickNote] Application initialized");
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "screen-selector" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    screen_manager::cancel(window.app_handle());
                }
            }
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    if let Err(error) = window.hide() {
                        eprintln!("[QuickNote] Close error: {error}");
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            hide_capture_window,
            inbox::load_capture_draft,
            inbox::persist_capture_draft,
            inbox::archive_capture,
            inbox::list_captures,
            inbox::load_inbox_capture,
            inbox::delete_inbox_capture,
            workspace::get_workspace,
            workspace::choose_workspace,
            workspace::save_markdown,
            knowledge::rebuild_knowledge,
            knowledge::knowledge_status,
            knowledge::search_knowledge,
            clipboard_manager::read_clipboard_text,
            clipboard_manager::read_clipboard_image,
            selection_manager::take_selection_results,
            screen_manager::screen_preview,
            screen_manager::finish_screen_selection,
            screen_manager::cancel_screen_selection,
            screen_manager::take_screen_result
        ])
        .run(tauri::generate_context!())
        .expect("Error while running QuickNote");
}
