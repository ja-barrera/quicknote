use std::{fs, io::Read, path::{Path, PathBuf}, time::Duration};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::Serialize;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager, WebviewWindow};
use super::workspace;

const SCHEMA: &str = include_str!("migrations/knowledge_001.sql");
const MAX_FILE: u64 = 4 * 1024 * 1024;
const MAX_TOTAL: u64 = 256 * 1024 * 1024;
const MAX_ENTRIES: usize = 100_000;
const MAX_NOTES: usize = 20_000;
fn fail(e: impl std::fmt::Display) -> String { format!("Índice local: {e}") }
fn open(path: &Path) -> Result<Connection,String> {
    let mut c = Connection::open(path).map_err(fail)?;
    c.busy_timeout(Duration::from_secs(5)).map_err(fail)?;
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate).map_err(fail)?;
    match tx.pragma_query_value(None,"user_version",|r| r.get::<_,i64>(0)).map_err(fail)? {
        0 => tx.execute_batch(SCHEMA).map_err(fail)?,
        1 => (),
        _ => return Err(fail("versión de esquema incompatible")),
    }
    tx.commit().map_err(fail)?;
    Ok(c)
}
fn is_link(m: &fs::Metadata) -> bool {
    #[cfg(windows)]
    { use std::os::windows::fs::MetadataExt; m.file_type().is_symlink() || m.file_attributes() & 0x400 != 0 }
    #[cfg(not(windows))]
    { m.file_type().is_symlink() }
}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct IndexStatus { count: i64, skipped: i64, indexed_at: String }
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct NoteSummary { path: String, title: String, preview: String, hash: String }
fn status(c: &Connection, root: &str) -> Result<Option<IndexStatus>,String> {
    c.query_row("SELECT (SELECT count(*) FROM notes), skipped, indexed_at FROM index_state WHERE id=1 AND root=?1", [root], |r| Ok(IndexStatus {count:r.get(0)?,skipped:r.get(1)?,indexed_at:r.get(2)?})).optional().map_err(fail)
}
fn title_for(body: &str, path: &Path) -> String {
    body.lines().find_map(|line| line.strip_prefix("# ").map(str::trim).filter(|s| !s.is_empty()))
        .unwrap_or_else(|| path.file_stem().and_then(|s|s.to_str()).unwrap_or("Sin título"))
        .chars().take(240).collect()
}
fn rebuild(c: &mut Connection, root: &Path, key: &str) -> Result<IndexStatus,String> {
    let root = root.canonicalize().map_err(fail)?;
    if !root.is_dir() { return Err(fail("la carpeta no existe")); }
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate).map_err(fail)?;
    tx.execute("DELETE FROM notes", []).map_err(fail)?;
    let mut stack = vec![root.clone()];
    let (mut count,mut skipped,mut entries,mut total) = (0usize,0i64,0usize,0u64);
    {
        let mut insert = tx.prepare("INSERT INTO notes(path,title,body,hash) VALUES(?1,?2,?3,?4)").map_err(fail)?;
        while let Some(dir) = stack.pop() {
            for entry in fs::read_dir(dir).map_err(fail)? {
                let entry = entry.map_err(fail)?;
                entries += 1;
                if entries > MAX_ENTRIES { return Err(fail("demasiadas entradas; se conserva el índice anterior")); }
                let p = entry.path();
                let m = fs::symlink_metadata(&p).map_err(fail)?;
                if is_link(&m) { skipped += 1; continue; }
                if m.is_dir() {
                    if !entry.file_name().to_string_lossy().starts_with('.') { stack.push(p); }
                    continue;
                }
                if !m.is_file() || !p.extension().and_then(|s|s.to_str()).is_some_and(|s|s.eq_ignore_ascii_case("md")) { continue; }
                if m.len()>MAX_FILE { skipped+=1; continue; }
                let mut bytes = Vec::new();
                fs::File::open(&p).map_err(fail)?.take(MAX_FILE+1).read_to_end(&mut bytes).map_err(fail)?;
                if bytes.len() as u64 > MAX_FILE { skipped+=1; continue; }
                let Ok(body) = std::str::from_utf8(&bytes) else { skipped+=1; continue; };
                let relative = p.strip_prefix(&root).map_err(fail)?;
                let Some(relative) = relative.to_str() else { skipped+=1; continue; };
                total += bytes.len() as u64;
                if total > MAX_TOTAL || count >= MAX_NOTES { return Err(fail("límite de tamaño del índice; se conserva el índice anterior")); }
                let hash = format!("{:x}",Sha256::digest(&bytes));
                insert.execute(params![relative.replace('\\',"/"),title_for(body.trim_start_matches('\u{feff}'),&p),body,hash]).map_err(fail)?;
                count+=1;
            }
        }
    }
    tx.execute("INSERT INTO index_state VALUES(1,?1,strftime('%Y-%m-%dT%H:%M:%SZ','now'),?2) ON CONFLICT(id) DO UPDATE SET root=excluded.root,indexed_at=excluded.indexed_at,skipped=excluded.skipped",params![key,skipped]).map_err(fail)?;
    tx.commit().map_err(fail)?;
    status(c,key)?.ok_or_else(||fail("estado ausente"))
}
fn query_terms(input: &str) -> String {
    input.split(|c:char| !c.is_alphanumeric()).filter(|s| !s.is_empty()).take(16).map(|s|format!("\"{s}\"")).collect::<Vec<_>>().join(" AND ")
}
fn search(c: &Connection, root: &str, input: &str) -> Result<Vec<NoteSummary>,String> {
    if status(c,root)?.is_none() { return Ok(vec![]); }
    let terms = query_terms(input);
    let sql = if terms.is_empty() { "SELECT path,title,substr(body,1,240),hash FROM notes WHERE ?1='' ORDER BY title COLLATE NOCASE,path LIMIT 50" } else { "SELECT path,title,substr(snippet(notes,2,'','','…',24),1,480),hash FROM notes WHERE notes MATCH ?1 ORDER BY bm25(notes,1.0,5.0,1.0,0.0),path LIMIT 50" };
    let mut stmt = c.prepare(sql).map_err(fail)?;
    let rows=stmt.query_map([terms],|r| Ok(NoteSummary {path:r.get(0)?,title:r.get(1)?,preview:r.get(2)?,hash:r.get(3)?})).map_err(fail)?;
    rows.collect::<Result<Vec<_>,_>>().map_err(fail)
}
static INDEX_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
async fn run<T:Send+'static>(app:AppHandle, window:WebviewWindow, expected_workspace:String, op:impl FnOnce(&mut Connection,&Path,&str)->Result<T,String>+Send+'static)->Result<T,String> {
    if window.label()!="main" { return Err(fail("ventana no autorizada")); }
    tauri::async_runtime::spawn_blocking(move || {
        let _guard=INDEX_LOCK.lock().map_err(fail)?;
        let root=workspace::load(&app)?.ok_or_else(||fail("selecciona una carpeta"))?;
        if root.to_string_lossy()!=expected_workspace.as_str() { return Err(fail("la carpeta cambió")); }
        let dir=app.path().app_local_data_dir().map_err(fail)?;
        fs::create_dir_all(&dir).map_err(fail)?;
        let result=op(&mut open(&dir.join("knowledge.sqlite3"))?,&root,&expected_workspace)?;
        if workspace::load(&app)?.as_ref()!=Some(&root) { return Err(fail("la carpeta cambió durante la operación")); }
        Ok(result)
    }).await.map_err(fail)?
}
#[tauri::command]
pub async fn rebuild_knowledge(app:AppHandle,window:WebviewWindow,expected_workspace:String)->Result<IndexStatus,String> { run(app,window,expected_workspace,rebuild).await }
#[tauri::command]
pub async fn knowledge_status(app:AppHandle,window:WebviewWindow,expected_workspace:String)->Result<Option<IndexStatus>,String> { run(app,window,expected_workspace,|c,_,key|status(c,key)).await }
#[tauri::command]
pub async fn search_knowledge(app:AppHandle,window:WebviewWindow,expected_workspace:String,query:String)->Result<Vec<NoteSummary>,String> {
    if query.len()>1024 { return Err(fail("consulta demasiado larga")); }
    run(app,window,expected_workspace,move |c,_,key|search(c,key,&query)).await
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn index_search_and_refresh() {
        let d=tempfile::tempdir().unwrap(); let root=d.path().join("notes"); fs::create_dir_all(root.join("sub")).unwrap();
        fs::write(root.join("sub/a.MD"),"# Arquitectura\nDiseño hexagonal").unwrap();
        fs::write(root.join("b.md"),"Docker redes").unwrap(); fs::write(root.join("skip.txt"),"ignore").unwrap();
        let mut c=open(&d.path().join("index.db")).unwrap();
        assert_eq!(rebuild(&mut c,&root,"one").unwrap().count,2);
        let rows=search(&c,"one","diseno hexagonal").unwrap(); assert_eq!(rows.len(),1); assert_eq!(rows[0].path,"sub/a.MD"); assert_eq!(rows[0].hash.len(),64);
        assert!(search(&c,"other","Docker").unwrap().is_empty());
        fs::remove_file(root.join("b.md")).unwrap(); rebuild(&mut c,&root,"one").unwrap(); assert!(search(&c,"one","Docker").unwrap().is_empty());
        assert!(rebuild(&mut c,&root.join("missing"),"one").is_err()); assert_eq!(status(&c,"one").unwrap().unwrap().count,1);
    }
    #[test] fn literal_queries() { assert_eq!(query_terms("a OR \"b*\""),"\"a\" AND \"OR\" AND \"b\""); }
}
