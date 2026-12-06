use base64::{engine::general_purpose::STANDARD, Engine as _};
use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_clipboard_manager::ClipboardExt;

const MAX_TEXT_BYTES: usize = 1024 * 1024;
const MAX_PIXELS: u64 = 16_000_000;
const MAX_PNG_BYTES: usize = 20 * 1024 * 1024;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapturedImage {
    width: u32,
    height: u32,
    png_base64: String,
}

#[tauri::command]
pub async fn read_clipboard_text(app: AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let text = app.clipboard().read_text().map_err(|_| {
            "No se pudo leer texto del portapapeles. Copia texto e inténtalo de nuevo.".to_string()
        })?;
        if text.trim().is_empty() {
            return Err("No hay texto para incorporar.".into());
        }
        if text.len() > MAX_TEXT_BYTES {
            return Err("El texto supera el límite de 1 MiB.".into());
        }
        Ok(text)
    })
    .await
    .map_err(|_| "No se pudo completar la lectura del portapapeles.".to_string())?
}

#[tauri::command]
pub async fn read_clipboard_image(app: AppHandle) -> Result<CapturedImage, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let image = app.clipboard().read_image().map_err(|_| {
            "No se pudo leer una imagen del portapapeles. Copia una imagen e inténtalo de nuevo.".to_string()
        })?;
        let (width, height) = (image.width(), image.height());
        let pixels = u64::from(width) * u64::from(height);
        if pixels == 0 || pixels > MAX_PIXELS {
            return Err("La imagen está vacía o supera los 16 megapíxeles.".into());
        }
        if image.rgba().len() as u64 != pixels * 4 {
            return Err("Los datos de la imagen no son válidos.".into());
        }
        let mut png = Vec::new();
        PngEncoder::new(&mut png)
            .write_image(image.rgba(), width, height, ExtendedColorType::Rgba8)
            .map_err(|_| "No se pudo convertir la imagen a PNG.".to_string())?;
        if png.len() > MAX_PNG_BYTES {
            return Err("La imagen PNG supera el límite de 20 MiB.".into());
        }
        Ok(CapturedImage {
            width,
            height,
            png_base64: STANDARD.encode(png),
        })
    })
    .await
    .map_err(|_| "No se pudo completar la lectura de la imagen.".to_string())?
}
