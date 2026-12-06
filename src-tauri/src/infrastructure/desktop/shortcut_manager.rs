use tauri::App;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use super::{screen_manager, selection_manager, window_manager};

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
    let selection = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyC);
    // A conflict with another application must not disable normal capture.
    match app.global_shortcut().on_shortcut(selection, |app, _, event| {
        if event.state() == ShortcutState::Pressed {
            if !screen_manager::active() { selection_manager::capture(app); }
        }
    }) {
        Ok(()) => println!("[QuickNote] Registered shortcut: Ctrl+Shift+C"),
        Err(error) => eprintln!("[QuickNote] Selection shortcut unavailable: {error}"),
    }
    let screen = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyS);
    match app.global_shortcut().on_shortcut(screen, |app, _, event| {
        if event.state() == ShortcutState::Pressed { screen_manager::start(app); }
    }) {
        Ok(()) => println!("[QuickNote] Registered shortcut: Ctrl+Shift+S"),
        Err(error) => eprintln!("[QuickNote] Screen shortcut unavailable: {error}"),
    }
    Ok(())
}
