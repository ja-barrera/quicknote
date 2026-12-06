use serde::Serialize;
use std::sync::{atomic::{AtomicBool, Ordering}, Mutex};
use tauri::{AppHandle, Emitter};
use super::window_manager;

static BUSY: AtomicBool = AtomicBool::new(false);
static RESULTS: Mutex<Vec<SelectionResult>> = Mutex::new(Vec::new());
const EVENT: &str = "quicknote-selection-ready";
const MAX_BYTES: usize = 1024 * 1024;

#[derive(Serialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "value")]
pub enum SelectionResult {
    Text(String),
    Error(String),
}

#[tauri::command]
pub fn take_selection_results() -> Vec<SelectionResult> {
    let mut results = RESULTS.lock().unwrap_or_else(|e| e.into_inner());
    std::mem::take(&mut *results)
}

pub fn capture(app: &AppHandle) {
    if BUSY.swap(true, Ordering::AcqRel) { return; }
    // Do not read another selection while previous results are undelivered.
    if !RESULTS.lock().unwrap_or_else(|e| e.into_inner()).is_empty() {
        BUSY.store(false, Ordering::Release);
        let _ = app.emit(EVENT, ());
        let _ = window_manager::show(app);
        return;
    }
    let source = platform::foreground();
    let app = app.clone();
    let worker_app = app.clone();
    let worker = std::thread::Builder::new().name("quicknote-selection".into()).spawn(move || {
        let result = match platform::read(source) {
            Ok(text) => SelectionResult::Text(text),
            Err(error) => SelectionResult::Error(error),
        };
        RESULTS.lock().unwrap_or_else(|e| e.into_inner()).push(result);
        let ui = worker_app.clone();
        if let Err(error) = worker_app.run_on_main_thread(move || {
            let _ = ui.emit(EVENT, ());
            if let Err(error) = window_manager::show(&ui) {
                eprintln!("[QuickNote] Selection window error: {error}");
            }
            BUSY.store(false, Ordering::Release);
        }) {
            BUSY.store(false, Ordering::Release);
            eprintln!("[QuickNote] Selection dispatch error: {error}");
        }
    });
    if let Err(error) = worker {
        BUSY.store(false, Ordering::Release);
        eprintln!("[QuickNote] Selection worker error: {error}");
    }
}

#[cfg(windows)]
mod platform {
    use super::MAX_BYTES;
    use windows::Win32::{
        Foundation::HWND,
        System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED},
        UI::{Accessibility::{CUIAutomation, IUIAutomation, IUIAutomationTextPattern, UIA_TextPatternId}, WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId}},
    };

    // COM interfaces are created and dropped exclusively on the worker thread.
    struct ComGuard;
    impl Drop for ComGuard {
        fn drop(&mut self) { unsafe { CoUninitialize() }; }
    }

    pub fn foreground() -> usize { unsafe { GetForegroundWindow().0 as usize } }

    pub fn read(source: usize) -> Result<String, String> {
        if source == 0 || foreground() != source {
            return Err("La ventana de origen cambió. Selecciona el texto e inténtalo de nuevo.".into());
        }
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(HWND(source as *mut _), Some(&mut pid)); }
        if pid == 0 || pid == std::process::id() {
            return Err("Selecciona texto en otra aplicación antes de usar Ctrl+Shift+C.".into());
        }
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok() }
            .map_err(|_| "No se pudo iniciar Windows UI Automation.".to_string())?;
        let _com = ComGuard;
        let result = read_selection();
        if foreground() != source {
            return Err("La ventana de origen cambió durante la captura. Inténtalo de nuevo.".into());
        }
        result
    }

    fn read_selection() -> Result<String, String> {
        let unavailable = || "Esta aplicación no expone una selección de texto. Usa Ctrl+C e Importar texto.".to_string();
        unsafe {
            let automation: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
                .map_err(|_| unavailable())?;
            let mut element = automation.GetFocusedElement().map_err(|_| unavailable())?;
            let walker = automation.RawViewWalker().map_err(|_| unavailable())?;
            // Browsers may expose TextPattern on a document ancestor rather than the focused element.
            for _ in 0..8 {
                if element.CurrentIsPassword().map_err(|_| unavailable())?.as_bool() {
                    return Err("QuickNote no captura campos de contraseña.".into());
                }
                if let Ok(pattern) = element.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId) {
                    let ranges = pattern.GetSelection().map_err(|_| unavailable())?;
                    let count = ranges.Length().map_err(|_| unavailable())?;
                    if count > 128 { return Err("Demasiadas selecciones simultáneas.".into()); }
                    let mut parts = Vec::new();
                    let mut bytes = 0usize;
                    for i in 0..count {
                        // Request one extra UTF-16 unit to detect truncation; never read the whole document.
                        let range = ranges.GetElement(i).map_err(|_| unavailable())?;
                        let raw = range.GetText((MAX_BYTES + 1) as i32).map_err(|_| unavailable())?;
                        if raw.len() > MAX_BYTES { return Err("La selección supera el límite de 1 MiB.".into()); }
                        let text = raw.to_string();
                        if text.trim().is_empty() { continue; }
                        bytes += text.len() + if parts.is_empty() { 0 } else { 2 };
                        if bytes > MAX_BYTES { return Err("La selección supera el límite de 1 MiB.".into()); }
                        parts.push(text);
                    }
                    if parts.is_empty() { return Err("No hay texto seleccionado. Selecciona un fragmento e inténtalo de nuevo.".into()); }
                    return Ok(parts.join("\n\n"));
                }
                element = walker.GetParentElement(&element).map_err(|_| unavailable())?;
            }
            Err(unavailable())
        }
    }
}

#[cfg(not(windows))]
mod platform {
    pub fn foreground() -> usize { 0 }
    pub fn read(_: usize) -> Result<String, String> { Err("Captura de selección disponible solo en Windows.".into()) }
}
