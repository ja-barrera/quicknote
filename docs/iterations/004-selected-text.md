# Iteración 004 — Selected Text Capture

Base: 003 validada. Estado: validada por el usuario. Compatibilidad observada en el formulario: Bloc de notas, Word y Windows Terminal correctos; Chrome y Edge parciales; VS Code no funciona; lector PDF sin probar. TC-033 no marcado; no se presume validado.

Ctrl+Shift+C obtiene la selección mediante Windows UI Automation (TextPattern), antes de mostrar QuickNote. No simula teclas, no lee ni escribe el portapapeles en esta ruta. Añade el texto al borrador y conserva la imagen. Un hilo COM MTA realiza la lectura; una cola en memoria y un evento entregan el resultado al frontend. Se verifica la ventana de origen antes y después, se rechazan campos que UIA identifica como contraseña y se limita la selección a 1 MiB. No se captura continuamente. El atajo puede entrar en conflicto con otras aplicaciones; si falla el registro, los controles previos siguen disponibles. No se garantiza acceso a todos los programas: usar Ctrl+C e Importar texto cuando UIA no exponga selección. Un proveedor UIA lento puede demorar la captura; no hay cancelación ni timeout propio en esta PoC. No se garantiza detección de todos los campos sensibles. No persistencia.

## Instalación
Detener QuickNote, extraer ZIP en raíz con reemplazo, ejecutar `npm run tauri dev`. Cargo resuelve windows 0.62.2. Opcional: `npm run build` y `cargo check --manifest-path src-tauri/Cargo.toml`.

## Pruebas
- [ ] TC-028 Seleccionar texto en Bloc de notas, pulsar Ctrl+Shift+C; se muestra QuickNote con selección exacta.
- [ ] TC-029 Repetir en Edge/Chrome y Word si está disponible; registrar compatibilidad por aplicación.
- [ ] TC-030 Capturar dos fragmentos consecutivos; se añaden al borrador sin perder imagen.
- [ ] TC-031 Copiar antes un texto distinto; tras captura directa pegarlo en otra app y comprobar que no cambió.
- [ ] TC-032 Sin selección o en app incompatible: mensaje comprensible, borrador intacto.
- [ ] TC-033 Probar un campo de contraseña ficticio; no se incorpora su texto.
- [ ] TC-034 Regresión de atajo anterior, Esc, bandeja, importación de texto e imagen y salida.
- [ ] TC-035 Pulsaciones rápidas: sin ventanas duplicadas ni pérdida del borrador.

Referencias: https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/UI/Accessibility/struct.IUIAutomationTextPattern.html y https://v2.tauri.app/develop/calling-frontend/

Commit: `feat(capture): capture selected text via Windows UI Automation`
