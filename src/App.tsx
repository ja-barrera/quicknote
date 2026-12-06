import { useEffect, useMemo, useReducer, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";
import { getCurrentWindow } from "@tauri-apps/api/window";
import ScreenSelector from "./ScreenSelector";
import CaptureInbox from "./CaptureInbox";
import KnowledgeIndex from "./KnowledgeIndex";
import { createDraftWriter, isEmptyDraft } from "./captureDraft";
import type { CaptureDraft } from "./captureDraft";

type SelectionResult = { kind: "text" | "error"; value: string };

import { imageQueueReducer, initialImageQueue, MAX_PENDING_IMAGES } from "./imageQueue";
import type { CapturedImage } from "./imageQueue";

function CaptureWindow({ initial }: { initial: CaptureDraft }) {
  const [draft, setDraft] = useState(initial.text);
  const [images, dispatchImage] = useReducer(imageQueueReducer, { ...initialImageQueue, attachment: initial.attachment, pending: initial.pending });
  const { attachment, pending: imageQueue, warning } = images;
  const screenPending = imageQueue[0];
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const [workspace, setWorkspace] = useState<string | null>(null);
  const [title, setTitle] = useState(initial.title);
  const [inboxOpen, setInboxOpen] = useState(false);
  const [knowledgeOpen, setKnowledgeOpen] = useState(false);
  const [persistence, setPersistence] = useState<{ state: "saving" | "saved" | "error"; error?: string }>({state:"saved"});
  const snapshot = useMemo<CaptureDraft>(() => ({ title, text: draft, attachment, pending: imageQueue }), [title,draft,attachment,imageQueue]);
  const writer = useMemo(() => createDraftWriter<CaptureDraft>(value => invoke<void>("persist_capture_draft", {draft:value}), (state, error) => setPersistence({state,error:error === undefined ? undefined : String(error)})), []);
  useEffect(() => { writer.submit(snapshot); }, [writer,snapshot]);
  const [storageBusy, setStorageBusy] = useState(false);
  const [saved, setSaved] = useState("");
  const storageLock = useRef(false);
  const pending = useRef(false);

  useEffect(() => {
    let disposed = false;
    void invoke<string | null>("get_workspace").then(value => {
      if (!disposed) setWorkspace(value);
    }).catch(cause => { if (!disposed) setError(String(cause)); });
    return () => { disposed = true; };
  }, []);

  async function chooseWorkspace() {
    if (storageLock.current) return;
    storageLock.current = true;
    setStorageBusy(true);
    setError("");
    try {
      const selected = await invoke<string | null>("choose_workspace");
      if (selected !== null) setWorkspace(selected);
    } catch (cause) { setError(String(cause)); }
    finally { storageLock.current = false; setStorageBusy(false); }
  }

  async function saveNote() {
    if (storageLock.current || pending.current || imageQueue.length || !workspace || !title.trim() || (!draft.trim() && !attachment)) return;
    storageLock.current = true;
    setStorageBusy(true);
    setError("");
    setSaved("");
    try {
      const name = await invoke<string>("save_markdown", {
        title, text: draft, pngBase64: attachment?.pngBase64 ?? null, expectedWorkspace: workspace,
      });
      setSaved(`Guardado: ${name}. El borrador se conserva.`);
    } catch (cause) { setError(String(cause)); }
    finally { storageLock.current = false; setStorageBusy(false); }
  }

  function clearDraft() {
    if (storageLock.current || pending.current || imageQueue.length) return;
    if (!window.confirm("¿Vaciar el borrador actual? Los archivos guardados no se eliminarán.")) return;
    setDraft(""); setTitle(""); setSaved("");
    dispatchImage({ type: "remove" });
  }

  function loadInboxDraft(value: CaptureDraft) {
    if (!isEmptyDraft(snapshot) || storageLock.current || pending.current) return;
    setTitle(value.title); setDraft(value.text); setSaved("");
    dispatchImage({type:"restore", state:{attachment:value.attachment,pending:value.pending,warning:""}});
    setInboxOpen(false);
  }

  const inputRef = useRef<HTMLTextAreaElement>(null);

  async function hideWindow() {
    try {
      await invoke("hide_capture_window");
    } catch {
      setError("No se pudo ocultar la ventana.");
    }
  }

  async function importClipboard(kind: "text" | "image") {
    if (pending.current) return;
    pending.current = true;
    setBusy(true);
    setError("");
    try {
      if (kind === "text") {
        const text = await invoke<string>("read_clipboard_text");
        setDraft(previous => previous ? `${previous}\n\n${text}` : text);
      } else {
        dispatchImage({ type: "receive", image: await invoke<CapturedImage>("read_clipboard_image") });
      }
    } catch (cause) {
      setError(typeof cause === "string" ? cause : "No se pudo importar el contenido.");
    } finally {
      pending.current = false;
      setBusy(false);
      if (document.hasFocus()) inputRef.current?.focus();
    }
  }

  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    let reading = false;
    let again = false;
    async function drain() {
      if (disposed) return;
      if (reading) { again = true; return; }
      reading = true;
      try {
        do {
          again = false;
          const results = await invoke<SelectionResult[]>("take_selection_results");
          for (const result of results) {
            if (result.kind === "text") {
              setDraft(previous => previous ? `${previous}\n\n${result.value}` : result.value);
              setError("");
            } else {
              setError(result.value);
            }
          }
        } while (again && !disposed);
      } catch (cause) {
        console.error("Selection delivery failed", cause);
      } finally { reading = false; }
    }
    void listen("quicknote-selection-ready", () => { void drain(); }).then(stop => {
      if (disposed) stop();
      else { unlisten = stop; void drain(); }
    }).catch(cause => console.error("Selection listener failed", cause));
    const onFocus = () => { void drain(); };
    window.addEventListener("focus", onFocus);
    void drain();
    // Fallback for an event emitted before the webview listener is ready.
    const timer = window.setInterval(() => { if (document.hasFocus()) void drain(); }, 1000);
    return () => {
      disposed = true;
      unlisten?.();
      window.removeEventListener("focus", onFocus);
      window.clearInterval(timer);
    };
  }, []);

  useEffect(() => {
    let reading = false;
    let again = false;
    let disposed = false;
    let unlisten: (() => void) | undefined;
    async function drainScreen() {
      if (disposed) return;
      if (reading) { again = true; return; }
      reading = true;
      try {
        do {
          again = false;
          type ScreenResult = {kind: "image"; value: CapturedImage} | {kind: "error"; value: string} | null;
          let result: ScreenResult;
          do {
            result = await invoke<ScreenResult>("take_screen_result");
            if (result?.kind === "image") dispatchImage({ type: "receive", image: result.value });
            else if (result?.kind === "error") setError(result.value);
          } while (result && !disposed);
        } while (again && !disposed);
      } catch (cause) { console.error("Screen delivery failed", cause); setError("No se pudo recibir la captura de pantalla."); }
      finally { reading = false; }
    }
    const onFocus = () => { void drainScreen(); };
    window.addEventListener("focus", onFocus);
    void listen("quicknote-screen-ready", onFocus).then(stop => {
      if (disposed) stop(); else { unlisten = stop; void drainScreen(); }
    }).catch(cause => console.error("Screen listener failed", cause));
    const timer = window.setInterval(onFocus, 500);
    void drainScreen();
    return () => { disposed = true; unlisten?.(); window.removeEventListener("focus", onFocus); window.clearInterval(timer); };
  }, []);

  useEffect(() => {
    const focusInput = () => inputRef.current?.focus();
    const handleKey = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !event.isComposing) {
        event.preventDefault();
        void hideWindow();
      }
    };
    window.addEventListener("focus", focusInput);
    window.addEventListener("keydown", handleKey);
    focusInput();
    return () => {
      window.removeEventListener("focus", focusInput);
      window.removeEventListener("keydown", handleKey);
    };
  }, []);

  return (
    <main className="capture-window">
      <header><div className="brand"><span className="mark">ϟ</span>QuickNote</div>
        <button className="close" onClick={hideWindow} aria-label="Ocultar QuickNote">×</button>
      </header>
      <section>
        <div className="inbox-heading"><h1>Captura una idea.</h1><div className="knowledge-nav"><button onClick={() => {setKnowledgeOpen(false); setInboxOpen(v => !v);}}>{inboxOpen ? "Volver al borrador" : "Bandeja…"}</button><button onClick={() => {setInboxOpen(false); setKnowledgeOpen(v => !v);}}>{knowledgeOpen ? "Volver" : "Notas…"}</button></div></div>
        {knowledgeOpen ? <KnowledgeIndex workspace={workspace} /> : inboxOpen ? <CaptureInbox draft={snapshot} canLoad={isEmptyDraft(snapshot) && !busy && !storageBusy} onLoad={loadInboxDraft} onClose={() => setInboxOpen(false)} /> : <>
        <span className="selection-hint">Texto · Ctrl+Shift+C | Región de pantalla · Ctrl+Shift+S</span>
        <div className="clipboard-actions" aria-busy={busy}>
          <button disabled={busy} onClick={() => void importClipboard("text")}>Importar texto</button>
          <button disabled={busy} onClick={() => void importClipboard("image")}>Importar imagen</button>
          {busy && <span role="status">Leyendo…</span>}
        </div>
        <div className="workspace-row">
          <span title={workspace ?? "Sin carpeta"}>{workspace ?? "Selecciona una carpeta de conocimiento"}</span>
          <button disabled={storageBusy} onClick={() => void chooseWorkspace()}>Carpeta…</button>
        </div>
        <input className="note-title" aria-label="Título de la nota" placeholder="Título de la nota" maxLength={120} value={title} onChange={e => setTitle(e.target.value)} />
        <textarea ref={inputRef} value={draft} onChange={event => setDraft(event.target.value)}
          placeholder="Escribe, pega o importa algo que quieras recordar…" aria-label="Contenido de la captura" />
        {attachment && <div className="attachment">
          <img src={`data:image/png;base64,${attachment.pngBase64}`} alt="Imagen adjunta" />
          <div><strong>Imagen adjunta</strong><span>{attachment.width} × {attachment.height} px</span></div>
          <button disabled={busy} onClick={() => dispatchImage({ type: "remove" })}>Quitar</button>
        </div>}
        {screenPending && <div className="attachment" role="group" aria-label="Confirmar reemplazo">
          <img src={`data:image/png;base64,${screenPending.pngBase64}`} alt="Nueva captura regional" />
          <div><strong>¿Reemplazar imagen adjunta?</strong><span>{screenPending.width} × {screenPending.height} px</span><span>{imageQueue.length} pendiente(s) de {MAX_PENDING_IMAGES}{imageQueue.length > 1 ? ` · ${imageQueue.length - 1} más en cola` : ""}</span></div>
          <button onClick={() => dispatchImage({ type: "accept" })}>Sí</button>
          <button onClick={() => dispatchImage({ type: "reject" })}>No</button>
        </div>}
        {warning && <small role="alert">{warning} <button onClick={() => dispatchImage({ type: "dismiss" })}>Cerrar aviso</button></small>}
        {error && <small role="alert">{error}</small>}
        {saved && <small role="status" className="saved-note">{saved}</small>}
        {imageQueue.length > 0 && <small>Resuelve las imágenes pendientes antes de guardar.</small>}
        <div className="storage-actions">
          <button className="save-note" disabled={storageBusy || busy || !workspace || !title.trim() || (!draft.trim() && !attachment) || imageQueue.length > 0} onClick={() => void saveNote()}>{storageBusy ? "Procesando…" : "Guardar Markdown"}</button>
          <button disabled={storageBusy || busy || imageQueue.length > 0} onClick={clearDraft}>Vaciar borrador</button>
        </div>
        <div className="actions"><span>{draft.length} caracteres</span>
          <button onClick={hideWindow}>Ocultar <kbd>Esc</kbd></button>
        </div>
        </>}
        <div className="draft-status" role="status">{persistence.state === "saving" ? "Guardando borrador local…" : persistence.state === "saved" ? "Borrador guardado localmente" : "Borrador sin guardar: " + persistence.error}{persistence.state === "error" && <button onClick={() => writer.retry()}>Reintentar</button>}</div>
      </section>
      <footer><span><i /> SQLite · Markdown local</span><span>Iteración 009</span></footer>
    </main>
  );
}

function CaptureBootstrap() {
  const [initial, setInitial] = useState<CaptureDraft | null>(null);
  const [error, setError] = useState("");
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    let disposed = false;
    setError("");
    void invoke<CaptureDraft>("load_capture_draft").then(value => { if (!disposed) setInitial(value); }).catch(e => { if (!disposed) setError(String(e)); });
    return () => { disposed = true; };
  }, [attempt]);
  if (initial) return <CaptureWindow initial={initial} />;
  return <main className="capture-window"><h1>QuickNote</h1><p>{error ? "No se pudo recuperar el borrador local. No se sobrescribirá la base de datos." : "Recuperando borrador local…"}</p>{error && <><small role="alert">{error}</small><button onClick={() => setAttempt(v=>v+1)}>Reintentar</button></>}<button onClick={() => void invoke("hide_capture_window")}>Ocultar</button></main>;
}
export default function App() {
  return getCurrentWindow().label === "screen-selector" ? <ScreenSelector /> : <CaptureBootstrap />;
}
