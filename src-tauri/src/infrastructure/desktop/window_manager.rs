use tauri::{AppHandle, Manager, WebviewWindow};

fn window(app: &AppHandle) -> Result<WebviewWindow, String> {
    app.get_webview_window("main")
        .ok_or_else(|| "Capture window not found".to_string())
}

pub fn show(app: &AppHandle) -> Result<(), String> {
    if super::screen_manager::active() { return Ok(()); }
    let window = window(app)?;
    window.show().map_err(|e| e.to_string())?;
    window.unminimize().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())
}

pub fn hide(app: &AppHandle) -> Result<(), String> {
    window(app)?.hide().map_err(|e| e.to_string())
}

pub fn toggle(app: &AppHandle) -> Result<(), String> {
    let window = window(app)?;
    if window.is_visible().map_err(|e| e.to_string())?
        && !window.is_minimized().map_err(|e| e.to_string())?
    {
        hide(app)
    } else {
        show(app)
    }
}
