# Fase 0
## Inicialización en PowerShell
Instalar Visual Studio C++ Build Tools (Desktop development with C++), WebView2, Rust MSVC, Node LTS y Git. https://v2.tauri.app/start/prerequisites/
```powershell
rustup update stable
rustc --version
cargo --version
node --version
npm --version
git --version
npm create tauri-app@latest
# Elegir quicknote, npm, TypeScript/JavaScript, React, TypeScript
cd quicknote
npm install
npm run tauri dev
```
## Pruebas de concepto (pendientes)
- [ ] Atajo global desde navegador y editor, conflicto de registro y liberación al salir.
- [ ] Ventana siempre encima, foco y Escape, restaurar contexto anterior.
- [ ] Texto: pegar explícitamente; evaluar selección mediante UI Automation o copia controlada, sin monitoreo continuo.
- [ ] Pantalla: evaluar captura regional Windows, DPI 100/150%, dos monitores y cancelación.
- [ ] Bandeja: ocultar ventana, reabrir y salir explícitamente.
- [ ] Markdown: crear archivo de prueba UTF-8, detectar modificación externa y rechazar ruta fuera de workspace.
- [ ] Calidad: npm run build, cargo fmt --check, cargo clippy, cargo test.
## Salida
Resultados registrados por prueba, versión del SO y herramientas, riesgos y decisión sobre captura nativa. No se considera superada sin ejecución en Windows.
## Fuentes
https://v2.tauri.app/start/create-project/
https://v2.tauri.app/plugin/global-shortcut/
https://v2.tauri.app/plugin/clipboard/
https://v2.tauri.app/security/capabilities/
