use std::{fs, io::Write, path::Path, time::{SystemTime, UNIX_EPOCH}};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use tempfile::NamedTempFile;

fn fail(e: impl std::fmt::Display) -> String { format!("No se pudo guardar: {e}") }
fn slug(title: &str) -> String {
    let s: String = title.chars().take(60).map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    let s = s.trim_matches('-');
    if s.is_empty() { "nota".into() } else { s.into() }
}
fn write_new(dir: &Path, name: &str, bytes: &[u8]) -> Result<(), String> {
    let mut temp = NamedTempFile::new_in(dir).map_err(fail)?;
    temp.write_all(bytes).map_err(fail)?;
    temp.as_file().sync_all().map_err(fail)?;
    temp.persist_noclobber(dir.join(name)).map_err(fail)?;
    Ok(())
}
fn decode_png(encoded: &str) -> Result<Vec<u8>, String> {
    const MAX: usize = 20 * 1024 * 1024;
    if encoded.len() > (MAX + 2) / 3 * 4 { return Err("Imagen demasiado grande.".into()); }
    let bytes = STANDARD.decode(encoded).map_err(fail)?;
    if bytes.len() > MAX { return Err("Imagen demasiado grande.".into()); }
    use image::ImageDecoder;
    let decoder = image::codecs::png::PngDecoder::new(std::io::Cursor::new(&bytes)).map_err(fail)?;
    let (w,h) = decoder.dimensions();
    if w == 0 || h == 0 || u64::from(w)*u64::from(h) > 16_000_000 { return Err("Dimensiones de imagen no válidas.".into()); }
    // Decode to verify the complete PNG, not just its header.
    image::load_from_memory_with_format(&bytes, image::ImageFormat::Png).map_err(fail)?;
    Ok(bytes)
}
pub fn save(root: &Path, title: &str, text: &str, png: Option<&str>) -> Result<String, String> {
    let title = title.trim();
    if title.is_empty() || title.chars().count() > 120 || title.chars().any(char::is_control) { return Err("Escribe un título de 1 a 120 caracteres, en una sola línea.".into()); }
    if text.len() > 4 * 1024 * 1024 { return Err("El borrador supera 4 MiB.".into()); }
    if text.trim().is_empty() && png.is_none() { return Err("El borrador está vacío.".into()); }
    let bytes = png.map(decode_png).transpose()?;
    let root = root.canonicalize().map_err(fail)?;
    if !root.is_dir() { return Err("La carpeta de conocimiento no está disponible.".into()); }
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_err(fail)?.as_nanos();
    let stem = format!("qn-{stamp}-{}", slug(title));
    let note = format!("{stem}.md");
    let asset = format!("{stem}.png");
    let mut body = format!("# {title}\n\n{text}\n");
    if let Some(bytes) = bytes {
        body.push_str(&format!("\n![Imagen adjunta]({asset})\n"));
        write_new(&root, &asset, &bytes)?;
        if let Err(e) = write_new(&root, &note, body.as_bytes()) {
            return match fs::remove_file(root.join(&asset)) { Ok(()) => Err(e), Err(cleanup) => Err(format!("{e}. No se pudo retirar el adjunto nuevo: {cleanup}")) };
        }
    } else { write_new(&root, &note, body.as_bytes())?; }
    Ok(note)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn creates_without_overwriting() {
        let dir = tempfile::tempdir().unwrap();
        let a = save(dir.path(), "../CON", "áé\ntexto", None).unwrap();
        let b = save(dir.path(), "../CON", "otro", None).unwrap();
        assert_ne!(a,b); assert!(fs::read_to_string(dir.path().join(a)).unwrap().contains("áé\ntexto"));
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(),2);
    }
    #[test] fn rejects_empty_and_bad_image() {
        let dir = tempfile::tempdir().unwrap();
        assert!(save(dir.path(), "Nota", " ", None).is_err());
        assert!(save(dir.path(), "Nota", "texto", Some("bad")).is_err());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(),0);
    }
    #[test] fn no_clobber() {
        let dir = tempfile::tempdir().unwrap();
        write_new(dir.path(), "test.md", b"original").unwrap();
        assert!(write_new(dir.path(), "test.md", b"new").is_err());
        assert_eq!(fs::read(dir.path().join("test.md")).unwrap(), b"original");
    }
    #[test] fn image_relative_link() {
        use image::{ImageEncoder, ExtendedColorType};
        let mut png = Vec::new();
        image::codecs::png::PngEncoder::new(&mut png).write_image(&[255,0,0,255],1,1,ExtendedColorType::Rgba8).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let note = save(dir.path(), "Imagen", "", Some(&STANDARD.encode(&png))).unwrap();
        let asset = note.replace(".md", ".png");
        assert_eq!(fs::read(dir.path().join(&asset)).unwrap(), png);
        assert!(fs::read_to_string(dir.path().join(note)).unwrap().contains(&format!("({asset})")));
    }
}
