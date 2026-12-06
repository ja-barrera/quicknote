use std::{fs, io::Write, path::PathBuf};
use tauri::{AppHandle, Manager, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use tempfile::NamedTempFile;
use super::markdown;

fn config(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_config_dir().map_err(|e| e.to_string())?.join("workspace.json"))
}
pub(super) fn load(app: &AppHandle) -> Result<Option<PathBuf>, String> {
    match fs::read(config(app)?) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| format!("Configuración inválida: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}
fn store(app: &AppHandle, path: &PathBuf) -> Result<(), String> {
    let target = config(app)?;
    let dir = target.parent().ok_or("Ruta de configuración inválida")?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut file = NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    serde_json::to_writer(&mut file, path).map_err(|e| e.to_string())?;
    file.flush().map_err(|e| e.to_string())?;
    file.as_file().sync_all().map_err(|e| e.to_string())?;
    file.persist(target).map_err(|e| e.to_string())?;
    Ok(())
}
fn main_only(window: &WebviewWindow) -> Result<(), String> {
    if window.label() != "main" { return Err("Operación no autorizada para esta ventana.".into()); }
    Ok(())
}
#[tauri::command]
pub async fn get_workspace(app: AppHandle, window: WebviewWindow) -> Result<Option<String>, String> {
    main_only(&window)?;
    Ok(load(&app)?.map(|p| p.to_string_lossy().into_owned()))
}
#[tauri::command]
pub async fn choose_workspace(app: AppHandle, window: WebviewWindow) -> Result<Option<String>, String> {
    main_only(&window)?;
    let dialog = app.dialog().file().set_title("Seleccionar carpeta de conocimiento").set_parent(&window);
    tauri::async_runtime::spawn_blocking(move || {
        let Some(selected) = dialog.blocking_pick_folder() else { return Ok(None); };
        let path = selected.into_path().map_err(|e| e.to_string())?;
        if !path.is_dir() { return Err("Selecciona una carpeta existente.".into()); }
        store(&app, &path)?;
        Ok(Some(path.to_string_lossy().into_owned()))
    }).await.map_err(|e| e.to_string())?
}
#[tauri::command]
pub async fn save_markdown(app: AppHandle, window: WebviewWindow, title: String, text: String, png_base64: Option<String>, expected_workspace: String) -> Result<String, String> {
    main_only(&window)?;
    tauri::async_runtime::spawn_blocking(move || {
        let root = load(&app)?.ok_or("Selecciona una carpeta primero.")?;
        if root.to_string_lossy() != expected_workspace.as_str() { return Err("La carpeta cambió. Vuelve a seleccionar el destino.".into()); }
        markdown::save(&root, &title, &text, png_base64.as_deref())
    }).await.map_err(|e| e.to_string())?
}
