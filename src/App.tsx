import { useEffect, useReducer, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";
import { getCurrentWindow } from "@tauri-apps/api/window";
import ScreenSelector from "./ScreenSelector";

type SelectionResult = { kind: "text" | "error"; value: string };

import { imageQueueReducer, initialImageQueue, MAX_PENDING_IMAGES } from "./imageQueue";
import type { CapturedImage } from "./imageQueue";

function CaptureWindow() {
  const [draft, setDraft] = useState("");
  const [images, dispatchImage] = useReducer(imageQueueReducer, initialImageQueue);
  const { attachment, pending: imageQueue, warning } = images;
  const screenPending = imageQueue[0];
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const pending = useRef(false);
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
        <h1>Captura una idea.</h1>
        <span className="selection-hint">Texto · Ctrl+Shift+C | Región de pantalla · Ctrl+Shift+S</span>
        <div className="clipboard-actions" aria-busy={busy}>
          <button disabled={busy} onClick={() => void importClipboard("text")}>Importar texto</button>
          <button disabled={busy} onClick={() => void importClipboard("image")}>Importar imagen</button>
          {busy && <span role="status">Leyendo…</span>}
        </div>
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
        <div className="actions"><span>{draft.length} caracteres</span>
          <button onClick={hideWindow}>Ocultar <kbd>Esc</kbd></button>
        </div>
      </section>
      <footer><span><i /> Borrador en memoria · POC</span><span>Iteración 005.1</span></footer>
    </main>
  );
}

export default function App() {
  return getCurrentWindow().label === "screen-selector" ? <ScreenSelector /> : <CaptureWindow />;
}
