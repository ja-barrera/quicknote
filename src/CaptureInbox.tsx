import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { CaptureDraft, CaptureSummary } from "./captureDraft";

type Props = { draft: CaptureDraft; canLoad: boolean; onLoad: (draft: CaptureDraft) => void; onClose: () => void };
export default function CaptureInbox({draft, canLoad, onLoad, onClose}: Props) {
  const [items, setItems] = useState<CaptureSummary[]>([]);
  const [cursor, setCursor] = useState<number | null>(null);
  const [preview, setPreview] = useState<{id:number; draft:CaptureDraft} | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const lock = useRef(false);
  async function refresh(before: number | null) {
    setItems(await invoke<CaptureSummary[]>("list_captures", {before})); setCursor(before);
  }
  async function action(work: () => Promise<void>) {
    if (lock.current) return;
    lock.current = true; setBusy(true); setError(""); setNotice("");
    try { await work(); } catch (e) { setError(String(e)); }
    finally { lock.current = false; setBusy(false); }
  }
  useEffect(() => { void action(() => refresh(null)); }, []);
  const hasContent = !!draft.text.trim() || !!draft.attachment;
  return <div className="inbox-panel">
    <div className="inbox-heading"><h2>Bandeja local</h2><button onClick={onClose}>Volver</button></div>
    <p>Conserva copias independientes del borrador, incluidas las imágenes pendientes.</p>
    <button disabled={busy || !hasContent} onClick={() => void action(async () => {
      const id = await invoke<number>("archive_capture", {draft});
      setNotice(`Captura #${id} guardada. El borrador no se ha modificado.`);
      await refresh(null);
    })}>Guardar copia en bandeja</button>
    <div className="inbox-heading"><button disabled={busy} onClick={() => void action(() => refresh(null))}>Más recientes</button><button disabled={busy || items.length < 30} onClick={() => void action(() => refresh(items[items.length-1].id))}>Anteriores</button></div>
    {cursor !== null && <small>Mostrando capturas anteriores a #{cursor}.</small>}
    {!items.length && !busy && <p>No hay capturas en esta página.</p>}
    {items.map(item => <div className="inbox-item" key={item.id}>
      <strong>{item.title || "Sin título"}</strong><small>#{item.id} · {new Date(item.createdAt).toLocaleString()} · {item.imageCount} imagen(es)</small>
      <p>{item.preview || "Captura de imagen"}</p>
      <div className="inbox-heading"><button disabled={busy} onClick={() => void action(async () => { setPreview({id:item.id, draft:await invoke<CaptureDraft>("load_inbox_capture",{id:item.id})}); })}>Revisar</button>
      <button disabled={busy} onClick={() => { if (window.confirm(`¿Eliminar la copia #${item.id} de la bandeja? No se eliminarán notas Markdown.`)) void action(async () => { await invoke("delete_inbox_capture", {id:item.id}); if (preview?.id===item.id) setPreview(null); await refresh(cursor); }); }}>Eliminar</button></div>
    </div>)}
    {preview && <div className="inbox-item"><strong>Vista previa #{preview.id}: {preview.draft.title || "Sin título"}</strong><p>{preview.draft.text.slice(0,500)}{preview.draft.text.length>500 ? "…" : ""}</p>
      {preview.draft.attachment && <img className="inbox-preview" alt="Imagen guardada" src={`data:image/png;base64,${preview.draft.attachment.pngBase64}`}/>}
      <small>{preview.draft.pending.length} imagen(es) pendientes adicionales</small>
      {!canLoad && <small>Vacía primero el borrador actual (guarda una copia si lo necesitas).</small>}
      <button disabled={!canLoad || busy} onClick={() => onLoad(preview.draft)}>Cargar copia en borrador</button>
      <button onClick={() => setPreview(null)}>Cerrar vista previa</button>
    </div>}
    {busy && <small role="status">Trabajando con SQLite…</small>}
    {notice && <small role="status" className="saved-note">{notice}</small>}
    {error && <small role="alert">{error}</small>}
  </div>;
}
