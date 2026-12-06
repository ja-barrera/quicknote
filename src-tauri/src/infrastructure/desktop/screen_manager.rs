use base64::{engine::general_purpose::STANDARD, Engine as _};
use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder, RgbaImage};
use serde::Serialize;
use std::sync::{atomic::{AtomicBool, AtomicU64, Ordering}, Mutex};
use std::collections::VecDeque;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

const MAX_PIXELS: u64 = 16_000_000;
const MAX_PNG: usize = 20 * 1024 * 1024;
const LABEL: &str = "screen-selector";
static SESSION: AtomicU64 = AtomicU64::new(0);
static ACTIVE: AtomicBool = AtomicBool::new(false);
static RESTORE: AtomicBool = AtomicBool::new(false);
static SNAPSHOT: Mutex<Option<Snapshot>> = Mutex::new(None);
static RESULTS: Mutex<VecDeque<ScreenResult>> = Mutex::new(VecDeque::new());
const MAX_DELIVERY_RESULTS: usize = 8;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScreenImage { width: u32, height: u32, png_base64: String }
#[derive(Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum ScreenResult { Image(ScreenImage), Error(String) }
struct Snapshot { pixels: RgbaImage, preview: ScreenImage }

pub fn active() -> bool { ACTIVE.load(Ordering::Acquire) }
fn encode(pixels: &RgbaImage) -> Result<ScreenImage, String> {
    let (width, height) = pixels.dimensions();
    let mut png = Vec::new();
    PngEncoder::new(&mut png).write_image(pixels.as_raw(), width, height, ExtendedColorType::Rgba8)
        .map_err(|_| "No se pudo codificar la captura PNG.".to_string())?;
    if png.len() > MAX_PNG { return Err("La captura supera 20 MiB en PNG.".into()); }
    Ok(ScreenImage { width, height, png_base64: STANDARD.encode(png) })
}
fn selector(app: &AppHandle) -> Result<WebviewWindow, String> {
    app.get_webview_window(LABEL).ok_or_else(|| "No se encontró el selector de pantalla.".into())
}
fn release(app: &AppHandle, show_main: bool) {
    if let Ok(window) = selector(app) { let _ = window.hide(); }
    *SNAPSHOT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    ACTIVE.store(false, Ordering::Release);
    let restore = RESTORE.swap(false, Ordering::AcqRel);
    if show_main || restore { let _ = super::window_manager::show(app); }
}
fn deliver(app: &AppHandle, result: ScreenResult) {
    RESULTS.lock().unwrap_or_else(|e| e.into_inner()).push_back(result);
    if let Err(e) = app.emit_to("main", "quicknote-screen-ready", ()) {
        eprintln!("[QuickNote] Screen notification: {e}");
    }
}
fn fail(app: &AppHandle, error: String) {
    deliver(app, ScreenResult::Error(error));
    release(app, true);
}
pub fn cancel(app: &AppHandle) {
    // Cancellation is only available once the frozen frame is ready.
    if SNAPSHOT.lock().unwrap_or_else(|e| e.into_inner()).is_some() { release(app, false); }
}

pub fn start(app: &AppHandle) {
    if ACTIVE.swap(true, Ordering::AcqRel) { return; }
    let full = {
        let mut results = RESULTS.lock().unwrap_or_else(|e| e.into_inner());
        if results.len() >= MAX_DELIVERY_RESULTS {
            if results.len() == MAX_DELIVERY_RESULTS {
                results.push_back(ScreenResult::Error("Cola de entrega llena. Espera a que QuickNote reciba las capturas y vuelve a intentarlo.".into()));
            }
            true
        } else { false }
    };
    if full {
        ACTIVE.store(false, Ordering::Release);
        let _ = app.emit_to("main", "quicknote-screen-ready", ());
        let _ = super::window_manager::show(app);
        return;
    }
    SESSION.fetch_add(1, Ordering::AcqRel);
    let setup = || -> Result<(i32,i32,u32,u32,i32,i32), String> {
        let main = app.get_webview_window("main").ok_or("No se encontró QuickNote.")?;
        let cursor = app.cursor_position().map_err(|e| e.to_string())?;
        let monitor = app.monitor_from_point(cursor.x, cursor.y).map_err(|e| e.to_string())?
            .ok_or("No se encontró el monitor del cursor.")?;
        let position = monitor.position(); let size = monitor.size();
        if u64::from(size.width) * u64::from(size.height) > MAX_PIXELS { return Err("El monitor supera 16 megapíxeles.".into()); }
        let overlay = selector(app)?;
        overlay.hide().map_err(|e| e.to_string())?;
        RESTORE.store(main.is_visible().map_err(|e| e.to_string())?, Ordering::Release);
        main.hide().map_err(|e| e.to_string())?;
        overlay.set_position(PhysicalPosition::new(position.x, position.y)).map_err(|e| e.to_string())?;
        overlay.set_size(PhysicalSize::new(size.width, size.height)).map_err(|e| e.to_string())?;
        Ok((position.x, position.y, size.width, size.height, cursor.x as i32, cursor.y as i32))
    };
    let (x,y,w,h,cx,cy) = match setup() { Ok(v) => v, Err(e) => { fail(app,e); return; } };
    let worker_app = app.clone();
    if let Err(e) = std::thread::Builder::new().name("quicknote-screen".into()).spawn(move || {
        // Allow the window compositor to remove QuickNote before taking the snapshot.
        std::thread::sleep(std::time::Duration::from_millis(180));
        let frame = capture(cx,cy,w,h).and_then(|pixels| {
            let preview = encode(&pixels)?;
            Ok(Snapshot { pixels, preview })
        });
        let ui = worker_app.clone();
        if let Err(e) = worker_app.run_on_main_thread(move || {
            match frame {
                Ok(snapshot) => {
                    *SNAPSHOT.lock().unwrap_or_else(|e| e.into_inner()) = Some(snapshot);
                    let shown = selector(&ui).and_then(|window| {
                        window.set_position(PhysicalPosition::new(x,y)).map_err(|e| e.to_string())?;
                        window.set_size(PhysicalSize::new(w,h)).map_err(|e| e.to_string())?;
                        window.show().map_err(|e| e.to_string())?;
                        window.set_focus().map_err(|e| e.to_string())
                    });
                    if let Err(error) = shown { fail(&ui,error); }
                }
                Err(error) => fail(&ui,error),
            }
        }) { ACTIVE.store(false, Ordering::Release); eprintln!("[QuickNote] Screen dispatch: {e}"); }
    }) { fail(app,e.to_string()); }
}

#[cfg(windows)]
fn capture(x:i32,y:i32,w:u32,h:u32) -> Result<RgbaImage,String> {
    let monitor = xcap::Monitor::from_point(x,y).map_err(|e| e.to_string())?;
    let image = monitor.capture_image().map_err(|e| format!("No se pudo capturar el monitor: {e}"))?;
    if image.dimensions() != (w,h) { return Err("La resolución del monitor cambió o no coincide. Inténtalo de nuevo.".into()); }
    Ok(image)
}
#[cfg(not(windows))]
fn capture(_:i32,_:i32,_:u32,_:u32) -> Result<RgbaImage,String> { Err("Disponible solo en Windows.".into()) }

#[tauri::command]
pub fn screen_preview(window: WebviewWindow) -> Result<Option<ScreenImage>,String> {
    if window.label() != LABEL { return Err("Ventana no autorizada.".into()); }
    Ok(SNAPSHOT.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|s| s.preview.clone()))
}
#[tauri::command]
pub fn cancel_screen_selection(window: WebviewWindow) -> Result<(),String> {
    if window.label() != LABEL { return Err("Ventana no autorizada.".into()); }
    cancel(window.app_handle()); Ok(())
}
#[tauri::command]
pub async fn finish_screen_selection(window: WebviewWindow,x:u32,y:u32,width:u32,height:u32) -> Result<(),String> {
    if window.label() != LABEL { return Err("Ventana no autorizada.".into()); }
    let app = window.app_handle().clone();
    let session = SESSION.load(Ordering::Acquire);
    let cropped = tauri::async_runtime::spawn_blocking(move || {
        let guard = SNAPSHOT.lock().unwrap_or_else(|e| e.into_inner());
        let s = guard.as_ref().ok_or("No hay una captura activa.")?;
        if !valid_region(s.pixels.width(),s.pixels.height(),x,y,width,height) { return Err("Región inválida o demasiado pequeña.".into()); }
        encode(&image::imageops::crop_imm(&s.pixels,x,y,width,height).to_image())
    }).await.map_err(|e| e.to_string())??;
    // Serialize final UI operations on the desktop event loop.
    let ui = app.clone();
    app.run_on_main_thread(move || {
        if !active() || SESSION.load(Ordering::Acquire) != session { return; }
        deliver(&ui, ScreenResult::Image(cropped));
        release(&ui,true);
    }).map_err(|e| e.to_string())?;
    Ok(())
}
#[tauri::command]
pub fn take_screen_result(window: WebviewWindow) -> Result<Option<ScreenResult>,String> {
    if window.label() != "main" { return Err("Ventana no autorizada.".into()); }
    Ok(RESULTS.lock().unwrap_or_else(|e| e.into_inner()).pop_front())
}
fn valid_region(w:u32,h:u32,x:u32,y:u32,rw:u32,rh:u32) -> bool {
    rw >= 2 && rh >= 2 && x.checked_add(rw).is_some_and(|r| r <= w) && y.checked_add(rh).is_some_and(|r| r <= h)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bounds() {
        assert!(valid_region(1920,1080,0,0,1920,1080));
        assert!(valid_region(1920,1080,1918,1078,2,2));
        assert!(!valid_region(1920,1080,1919,1078,2,2));
        assert!(!valid_region(1920,1080,0,0,1,2));
        assert!(!valid_region(1920,1080,u32::MAX,0,2,2));
    }
}
