# Iteración 005 — Screen Region Capture

Base: 004 validada. Estado: entregada; compilación y pruebas Windows pendientes.

Ctrl+Shift+S congela el monitor bajo el cursor mediante XCap, tras ocultar QuickNote. Un webview separado muestra la imagen y permite arrastrar un rectángulo en cualquier dirección; el backend recorta en píxeles originales y devuelve PNG en memoria. Esc o Cancelar descartan; si la ventana principal estaba visible, se restaura. Una imagen previa requiere confirmación antes del reemplazo. No se usa el portapapeles ni se escriben capturas en disco. No hay captura continua. Se limita a un monitor por operación, 16 MP y 20 MiB PNG; contenido protegido puede aparecer negro. La demora de 180 ms para ocultar ventanas es heurística. No hay timeout propio para XCap. Las configuraciones de DPI y multimonitor necesitan validación real.

## Instalación
Detener aplicación, extraer ZIP en raíz con reemplazo, ejecutar `npm run tauri dev`. Cargo resuelve XCap 0.9.10. Opcional: `npm run build`, `cargo test --manifest-path src-tauri/Cargo.toml`.

## Pruebas
- [ ] TC-036 Atajo desde navegador: selector muestra monitor sin QuickNote.
- [ ] TC-037 Arrastrar en ambas diagonales; recorte coincide y dimensiones son correctas.
- [ ] TC-038 Esc y botón Cancelar preservan borrador y portapapeles.
- [ ] TC-039 Con imagen previa, rechazar y aceptar reemplazo; texto intacto.
- [ ] TC-040 Si hay dos monitores, repetir en cada uno; probar escala 125/150% si disponible.
- [ ] TC-041 Selección mínima, clic simple, bordes y capturas repetidas.
- [ ] TC-042 Regresión de texto seleccionado, importaciones y tray; salida sin bloqueo.
- [ ] TC-043 Comparar portapapeles antes/después de captura.

Commit: `feat(capture): add screen region selector`
