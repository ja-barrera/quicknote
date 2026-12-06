import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type IndexStatus = { count: number; skipped: number; indexedAt: string };
type Note = { path: string; title: string; preview: string; hash: string };
export default function KnowledgeIndex({ workspace }: { workspace: string | null }) {
  const [status, setStatus] = useState<IndexStatus | null>(null);
  const [rows, setRows] = useState<Note[]>([]);
  const [query, setQuery] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const generation = useRef(0);
  useEffect(() => {
    const token = ++generation.current;
    setStatus(null); setRows([]); setError(""); setBusy(!!workspace);
    if (workspace) void (async () => {
      try {
        const s = await invoke<IndexStatus | null>("knowledge_status", {expectedWorkspace:workspace});
        const r = s ? await invoke<Note[]>("search_knowledge", {expectedWorkspace:workspace,query:""}) : [];
        if (generation.current === token) { setStatus(s); setRows(r); }
      } catch (e) { if (generation.current === token) setError(String(e)); }
      finally { if (generation.current === token) setBusy(false); }
    })();
    return () => { generation.current++; };
  }, [workspace]);
  async function execute(refresh: boolean) {
    if (!workspace || busy) return;
    const token = ++generation.current;
    setBusy(true); setError("");
    try {
      if (refresh) {
        const s = await invoke<IndexStatus>("rebuild_knowledge", {expectedWorkspace:workspace});
        if (generation.current === token) setStatus(s);
      }
      const r = await invoke<Note[]>("search_knowledge", {expectedWorkspace:workspace,query});
      if (generation.current === token) setRows(r);
    } catch(e) { if (generation.current === token) setError(String(e)); }
    finally { if (generation.current === token) setBusy(false); }
  }
  return <div className="inbox-panel knowledge-panel">
    <h2>Base de conocimiento</h2>
    <p>{workspace ?? "Selecciona una carpeta desde el borrador."}</p>
    <button disabled={!workspace || busy} onClick={() => void execute(true)}>{busy ? "Procesando…" : "Actualizar índice"}</button>
    {status ? <small>{status.count} notas · {status.skipped} elementos omitidos · {new Date(status.indexedAt).toLocaleString()}</small> : <small>Sin índice para esta carpeta.</small>}
    <form className="knowledge-search" onSubmit={e => {e.preventDefault(); void execute(false);}}>
      <input className="note-title" aria-label="Buscar notas" placeholder="Buscar por palabras…" maxLength={250} value={query} onChange={e=>setQuery(e.target.value)} />
      <button disabled={!status || busy}>Buscar</button>
    </form>
    {error && <small role="alert">{error}</small>}
    {status && !busy && <small>{rows.length} resultados mostrados (máximo 50). El índice es una instantánea; actualízalo después de cambiar notas.</small>}
    {rows.map(n => <article className="inbox-item" key={n.path}><strong>{n.title}</strong><small>{n.path}</small><p>{n.preview}</p></article>)}
  </div>;
}
