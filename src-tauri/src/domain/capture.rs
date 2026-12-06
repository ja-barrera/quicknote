use serde::{Deserialize, Serialize};

pub const MAX_PENDING: usize = 8;
pub const MAX_SNAPSHOT_BYTES: usize = 64 * 1024 * 1024;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CaptureDraft {
    pub title: String,
    pub text: String,
    pub attachment: Option<CaptureImage>,
    pub pending: Vec<CaptureImage>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CaptureImage {
    pub width: u32,
    pub height: u32,
    pub png_base64: String,
}

impl CaptureDraft {
    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.title.trim().is_empty() && self.text.trim().is_empty() && self.attachment.is_none() && self.pending.is_empty()
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.title.chars().count() > 120 || self.title.chars().any(char::is_control) {
            return Err("Título no válido (máximo 120 caracteres, una línea).".into());
        }
        if self.text.len() > 4 * 1024 * 1024 {
            return Err("El texto supera 4 MiB.".into());
        }
        if self.pending.len() > MAX_PENDING || (self.attachment.is_none() && !self.pending.is_empty()) {
            return Err("Cola de imágenes no válida.".into());
        }
        let mut total = self.title.len() + self.text.len();
        for image in self.attachment.iter().chain(self.pending.iter()) {
            if image.width == 0 || image.height == 0 || u64::from(image.width) * u64::from(image.height) > 16_000_000 || image.png_base64.is_empty() || image.png_base64.len() > (20 * 1024 * 1024 + 2) / 3 * 4 {
                return Err("Imagen fuera de los límites permitidos.".into());
            }
            total = total.saturating_add(image.png_base64.len());
        }
        if total > MAX_SNAPSHOT_BYTES { return Err("El borrador supera 64 MiB codificados. Reduce las imágenes y reintenta.".into()); }
        Ok(())
    }
}
