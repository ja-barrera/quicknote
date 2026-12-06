import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

function App() {
  const [draft, setDraft] = useState("");
  const [error, setError] = useState("");
  const inputRef = useRef<HTMLTextAreaElement>(null);

  async function hideWindow() {
    try {
      setError("");
      await invoke("hide_capture_window");
    } catch (cause) {
      console.error(cause);
      setError("No se pudo ocultar la ventana.");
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
        <textarea ref={inputRef} value={draft} onChange={(event) => setDraft(event.target.value)}
          placeholder="Escribe o pega algo que quieras recordar..." aria-label="Contenido de la captura" />
        <div className="actions"><span>{draft.length} caracteres</span>
          <button onClick={hideWindow}>Ocultar <kbd>Esc</kbd></button>
        </div>
        {error && <small role="alert">{error}</small>}
      </section>
      <footer><span><i /> Borrador en memoria · POC</span><span>Iteración 001</span></footer>
    </main>
  );
}

export default App;
