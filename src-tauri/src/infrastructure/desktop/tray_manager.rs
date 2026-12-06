use tauri::{
    image::Image,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    App, AppHandle,
};

use super::window_manager;

const TRAY_ID: &str = "quicknote-tray";
const OPEN_ID: &str = "quicknote-open";
const HIDE_ID: &str = "quicknote-hide";
const EXIT_ID: &str = "quicknote-exit";

fn report(result: Result<(), String>) {
    if let Err(error) = result {
        eprintln!("[QuickNote] Tray window error: {error}");
    }
}

fn handle_menu(app: &AppHandle, id: &str) {
    match id {
        OPEN_ID => report(window_manager::show(app)),
        HIDE_ID => report(window_manager::hide(app)),
        EXIT_ID => app.exit(0),
        _ => {}
    }
}

pub fn register(app: &mut App) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, OPEN_ID, "Abrir captura (Ctrl+Shift+N)", true, None::<&str>)?;
    let hide = MenuItem::with_id(app, HIDE_ID, "Ocultar ventana", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let exit = MenuItem::with_id(app, EXIT_ID, "Salir de QuickNote", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &hide, &separator, &exit])?;

    // The raw RGBA icon is embedded in the executable; no runtime file lookup.
    let icon = Image::new(include_bytes!("../../../icons/quicknote-tray.rgba"), 32, 32);

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon)
        .tooltip("QuickNote — Ctrl+Shift+N")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| handle_menu(app, event.id.as_ref()))
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                report(window_manager::show(tray.app_handle()));
            }
        })
        .build(app)?;

    println!("[QuickNote] System tray initialized");
    Ok(())
}
