# Iteración 003 — Clipboard Capture

Base: iteración 002 validada por el usuario. Iteración 003 validada por el usuario en Windows (confirmación general; sin resultados individuales).

## Cambios
- Importar texto mediante botón: añade el contenido al borrador, sin borrar el anterior.
- Importar imagen mediante botón: muestra una vista previa PNG y dimensiones; admite una imagen adjunta. Reemplazar requiere confirmación. Quitar elimina solo la imagen.
- Lectura explícita, asíncrona desde Rust (spawn_blocking), sin monitor ni escritura del portapapeles. No se envían datos a servicios externos.
- Límites: texto importado 1 MiB por operación, imagen 16 millones de píxeles y PNG 20 MiB. El límite de imagen se verifica después de leerla del portapapeles.
- Se conservan los atajos, la bandeja y el cierre de ventana. Altura de ventana: 440 píxeles lógicos.
- Dependencias Cargo: tauri-plugin-clipboard-manager 2, image 0.25 (PNG), base64 0.22. No requiere cambios npm ni permisos de plugin en JS: las lecturas pasan por comandos propios Rust.

## Instalación
Detener QuickNote, extraer el ZIP en la raíz con reemplazo, ejecutar `npm run tauri dev`. Cargo actualiza Cargo.lock. No se incluyen archivos generados. Opcional: `npm run build` y `cargo check --manifest-path src-tauri/Cargo.toml`.

## Pruebas pendientes
- [ ] TC-019 Copiar texto externo, abrir QuickNote e importar; conserva acentos, saltos de línea y contenido.
- [ ] TC-020 Importar segundo texto; se añade al anterior, separado por dos saltos de línea.
- [ ] TC-021 Copiar una captura con Win+Shift+S; importar imagen; comprobar vista previa y dimensiones.
- [ ] TC-022 Cancelar reemplazo de imagen; conserva imagen y texto. Confirmar reemplazo; cambia solo imagen.
- [ ] TC-023 Quitar imagen; conserva texto.
- [ ] TC-024 Importar tipo no disponible; mensaje de error sin perder borrador ni adjunto.
- [ ] TC-025 Ocultar y mostrar; conserva texto e imagen.
- [ ] TC-026 Comprobar Ctrl+Shift+N, Esc, botón de cierre y bandeja. Salir termina el proceso.
- [ ] TC-027 Pegar en otra aplicación después de importar; portapapeles sigue intacto.

## Límites
No persistencia, OCR, IA, captura automática de selección ni captura regional propia. Ctrl+V ordinario funciona como pegado de texto del textarea; imágenes se importan con botón. Archivos de imagen copiados desde Explorador no son necesariamente imágenes del portapapeles. Los datos desaparecen al salir. No compilado en Windows en el entorno de entrega.

Referencia: https://v2.tauri.app/plugin/clipboard/

Commit: `feat(capture): import clipboard text and images`
