use tauri::App;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use super::window_manager;

pub fn register(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyN);
    app.global_shortcut().on_shortcut(shortcut, |app, _, event| {
        if event.state() == ShortcutState::Pressed {
            if let Err(error) = window_manager::toggle(app) {
                eprintln!("[QuickNote] Window error: {error}");
            }
        }
    })?;
    println!("[QuickNote] Registered shortcut: Ctrl+Shift+N");
    Ok(())
}
