use std::{fs, path::{Path, PathBuf}, time::Duration};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use image::ImageDecoder;
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::Serialize;
use tauri::{AppHandle, Manager, WebviewWindow};
use crate::domain::capture::{CaptureDraft, MAX_SNAPSHOT_BYTES};

const PAGE_SIZE: i64 = 30;
const SCHEMA: &str = include_str!("migrations/001_capture_inbox.sql");
fn fail(e: impl std::fmt::Display) -> String { format!("Bandeja local: {e}") }

fn open(path: &Path) -> Result<Connection, String> {
    let mut conn = Connection::open(path).map_err(fail)?;
    conn.busy_timeout(Duration::from_secs(5)).map_err(fail)?;
    conn.pragma_update(None, "synchronous", "FULL").map_err(fail)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(fail)?;
    let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0)).map_err(fail)?;
    match version {
        0 => { tx.execute_batch(SCHEMA).map_err(fail)?; }
        1 => {},
        _ => return Err("La base de datos requiere una versión más reciente de QuickNote.".into()),
    }
    tx.commit().map_err(fail)?;
    Ok(conn)
}

fn encode(draft: &CaptureDraft) -> Result<String, String> {
    draft.validate()?;
    // Validate the encoded bytes and PNG header, not only client-supplied dimensions.
    // The existing Markdown writer performs a full PNG decode before publishing a file.
    for img in draft.attachment.iter().chain(draft.pending.iter()) {
        let bytes = STANDARD.decode(&img.png_base64).map_err(fail)?;
        if bytes.len() > 20 * 1024 * 1024 { return Err("PNG superior a 20 MiB.".into()); }
        let decoder = image::codecs::png::PngDecoder::new(std::io::Cursor::new(&bytes)).map_err(fail)?;
        if decoder.dimensions() != (img.width, img.height) { return Err("Dimensiones PNG inconsistentes.".into()); }
    }
    let json = serde_json::to_string(draft).map_err(fail)?;
    if json.len() > MAX_SNAPSHOT_BYTES { return Err("El borrador serializado supera 64 MiB.".into()); }
    Ok(json)
}
fn decode(json: &str) -> Result<CaptureDraft, String> {
    if json.len() > MAX_SNAPSHOT_BYTES { return Err("Registro demasiado grande.".into()); }
    let draft: CaptureDraft = serde_json::from_str(json).map_err(fail)?;
    draft.validate()?;
    Ok(draft)
}
fn write_draft(conn: &Connection, draft: &CaptureDraft) -> Result<(), String> {
    let json = encode(draft)?;
    conn.execute("INSERT INTO active_draft(id,payload) VALUES(1,?1) ON CONFLICT(id) DO UPDATE SET payload=excluded.payload", [json]).map_err(fail)?;
    Ok(())
}
fn read_draft(conn: &Connection) -> Result<CaptureDraft, String> {
    let json: Option<String> = conn.query_row("SELECT payload FROM active_draft WHERE id=1", [], |r| r.get(0)).optional().map_err(fail)?;
    json.as_deref().map(decode).transpose().map(|d| d.unwrap_or_default())
}
fn archive(conn: &Connection, draft: &CaptureDraft) -> Result<i64, String> {
    if draft.text.trim().is_empty() && draft.attachment.is_none() { return Err("La captura no tiene contenido.".into()); }
    let json = encode(draft)?;
    let preview: String = draft.text.chars().take(160).collect();
    let count = draft.pending.len() + if draft.attachment.is_some() { 1 } else { 0 };
    conn.execute("INSERT INTO captures(title,preview,image_count,payload) VALUES (?1,?2,?3,?4)", params![draft.title,preview,count as i64,json]).map_err(fail)?;
    Ok(conn.last_insert_rowid())
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureSummary { id: i64, title: String, preview: String, image_count: i64, created_at: String }
fn list(conn: &Connection, before: Option<i64>) -> Result<Vec<CaptureSummary>, String> {
    let mut stmt = conn.prepare("SELECT id,title,preview,image_count,created_at FROM captures WHERE (?1 IS NULL OR id < ?1) ORDER BY id DESC LIMIT ?2").map_err(fail)?;
    let rows = stmt.query_map(params![before,PAGE_SIZE], |r| Ok(CaptureSummary { id:r.get(0)?, title:r.get(1)?, preview:r.get(2)?, image_count:r.get(3)?, created_at:r.get(4)? })).map_err(fail)?;
    rows.collect::<Result<Vec<_>,_>>().map_err(fail)
}
fn read_capture(conn: &Connection, id: i64) -> Result<CaptureDraft, String> {
    let json: String = conn.query_row("SELECT payload FROM captures WHERE id=?1", [id], |r| r.get(0)).optional().map_err(fail)?.ok_or("Captura no encontrada.")?;
    decode(&json)
}
fn delete_capture(conn: &Connection, id: i64) -> Result<(), String> {
    conn.execute("DELETE FROM captures WHERE id=?1", [id]).map_err(fail)?;
    Ok(())
}
fn db_path(app: &AppHandle, window: &WebviewWindow) -> Result<PathBuf, String> {
    if window.label() != "main" { return Err("Operación no autorizada para esta ventana.".into()); }
    let dir = app.path().app_local_data_dir().map_err(fail)?;
    fs::create_dir_all(&dir).map_err(fail)?;
    Ok(dir.join("captures.sqlite3"))
}
async fn run<T: Send + 'static>(app: AppHandle, window: WebviewWindow, operation: impl FnOnce(&Connection) -> Result<T,String> + Send + 'static) -> Result<T,String> {
    let path = db_path(&app,&window)?;
    tauri::async_runtime::spawn_blocking(move || operation(&open(&path)?)).await.map_err(fail)?
}
#[tauri::command]
pub async fn load_capture_draft(app: AppHandle, window: WebviewWindow) -> Result<CaptureDraft,String> { run(app,window,read_draft).await }
#[tauri::command]
pub async fn persist_capture_draft(app: AppHandle, window: WebviewWindow, draft: CaptureDraft) -> Result<(),String> { run(app,window,move |c| write_draft(c,&draft)).await }
#[tauri::command]
pub async fn archive_capture(app: AppHandle, window: WebviewWindow, draft: CaptureDraft) -> Result<i64,String> { run(app,window,move |c| archive(c,&draft)).await }
#[tauri::command]
pub async fn list_captures(app: AppHandle, window: WebviewWindow, before: Option<i64>) -> Result<Vec<CaptureSummary>,String> { run(app,window,move |c| list(c,before)).await }
#[tauri::command]
pub async fn load_inbox_capture(app: AppHandle, window: WebviewWindow, id: i64) -> Result<CaptureDraft,String> { run(app,window,move |c| read_capture(c,id)).await }
#[tauri::command]
pub async fn delete_inbox_capture(app: AppHandle, window: WebviewWindow, id: i64) -> Result<(),String> { run(app,window,move |c| delete_capture(c,id)).await }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::capture::CaptureImage;
    fn sample() -> CaptureDraft { CaptureDraft { title:"Nota".into(),text:"áé\ncontenido".into(), ..Default::default() } }
    #[test] fn restores_after_reopen() {
        let dir=tempfile::tempdir().unwrap(); let path=dir.path().join("test.db");
        let mut d=sample();
        use image::{ImageEncoder, ExtendedColorType};
        let mut png=Vec::new(); image::codecs::png::PngEncoder::new(&mut png).write_image(&[255,0,0,255],1,1,ExtendedColorType::Rgba8).unwrap();
        let img=CaptureImage {width:1,height:1,png_base64:STANDARD.encode(png)};
        d.attachment=Some(img.clone()); d.pending.push(img);
        { let c=open(&path).unwrap(); write_draft(&c,&d).unwrap(); archive(&c,&d).unwrap(); }
        let c=open(&path).unwrap(); assert_eq!(read_draft(&c).unwrap(),d); assert_eq!(read_capture(&c,1).unwrap(),d);
        write_draft(&c,&CaptureDraft::default()).unwrap(); assert!(read_draft(&c).unwrap().is_empty()); assert_eq!(read_capture(&c,1).unwrap(),d);
    }
    #[test] fn invalid_write_preserves_previous() {
        let c=open(Path::new(":memory:")).unwrap(); let d=sample(); write_draft(&c,&d).unwrap();
        let mut invalid=d.clone(); invalid.pending.push(CaptureImage{width:1,height:1,png_base64:"bad".into()});
        assert!(write_draft(&c,&invalid).is_err()); assert_eq!(read_draft(&c).unwrap(),d);
        assert!(archive(&c,&CaptureDraft::default()).is_err());
    }
    #[test] fn pagination_and_delete() {
        let c=open(Path::new(":memory:")).unwrap(); for _ in 0..31 {archive(&c,&sample()).unwrap();}
        let page=list(&c,None).unwrap(); assert_eq!(page.len(),30); assert_eq!(page[0].id,31);
        assert_eq!(list(&c,Some(page[29].id)).unwrap()[0].id,1);
        delete_capture(&c,31).unwrap(); assert!(read_capture(&c,31).is_err()); assert_eq!(list(&c,None).unwrap()[0].id,30);
    }
    #[test] fn rejects_future_schema() { let dir=tempfile::tempdir().unwrap(); let p=dir.path().join("future.db"); let c=Connection::open(&p).unwrap(); c.pragma_update(None,"user_version",99).unwrap(); drop(c); assert!(open(&p).is_err()); }
}
