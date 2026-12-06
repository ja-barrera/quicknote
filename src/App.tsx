import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

type CapturedImage = { width: number; height: number; pngBase64: string };

function App() {
  const [draft, setDraft] = useState("");
  const [attachment, setAttachment] = useState<CapturedImage | null>(null);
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
    if (kind === "image" && attachment && !window.confirm("¿Reemplazar la imagen adjunta?")) return;
    pending.current = true;
    setBusy(true);
    setError("");
    try {
      if (kind === "text") {
        const text = await invoke<string>("read_clipboard_text");
        setDraft(previous => previous ? `${previous}\n\n${text}` : text);
      } else {
        setAttachment(await invoke<CapturedImage>("read_clipboard_image"));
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
        <div className="clipboard-actions" aria-busy={busy}>
          <button disabled={busy} onClick={() => void importClipboard("text")}>Importar texto</button>
          <button disabled={busy} onClick={() => void importClipboard("image")}>Importar imagen</button>
          {busy && <span role="status">Leyendo…</span>}
        </div>
        <textarea ref={inputRef} value={draft} onChange={event => setDraft(event.target.value)}
          placeholder="Escribe, pega o importa algo que quieras recordar…" aria-label="Contenido de la captura" />
        {attachment && <div className="attachment">
          <img src={`data:image/png;base64,${attachment.pngBase64}`} alt="Imagen del portapapeles" />
          <div><strong>Imagen adjunta</strong><span>{attachment.width} × {attachment.height} px</span></div>
          <button disabled={busy} onClick={() => setAttachment(null)}>Quitar</button>
        </div>}
        {error && <small role="alert">{error}</small>}
        <div className="actions"><span>{draft.length} caracteres</span>
          <button onClick={hideWindow}>Ocultar <kbd>Esc</kbd></button>
        </div>
      </section>
      <footer><span><i /> Borrador en memoria · POC</span><span>Iteración 003</span></footer>
    </main>
  );
}

export default App;
