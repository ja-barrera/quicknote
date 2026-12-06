# Iteración 009 — Knowledge Base Index

Base requerida: 008 validada. Abre Notas… desde el borrador después de seleccionar una carpeta. Pulsa Actualizar índice y busca palabras. No modifica documentos originales ni la base de capturas. Nueva dependencia sha2 0.10; actualizar Cargo.lock con cargo check antes del quality gate.

## Diseño
- knowledge.sqlite3 en app_local_data_dir, esquema independiente v1, tabla FTS5 y estado del índice. Un único workspace indexado; cambiar de carpeta exige reconstrucción. Se conserva la instantánea previa hasta commit exitoso. Búsqueda por palabras completas AND, máximo 16 términos y 50 resultados; unicode61 sin distinción de acentos latinos. Consulta vacía lista títulos. Rutas relativas, primer encabezado H1 o nombre de archivo, cuerpo y SHA-256 del contenido original. Sin parser Markdown completo.
- Escaneo recursivo explícito, no vigilancia ni actualización automática tras guardar. Se omiten directorios con punto inicial, enlaces y reparse points, archivos no Markdown, UTF-8 inválido y Markdown >4 MiB. Los contadores de omitidos no cuentan otros formatos ni carpetas ocultas. Errores de lectura y límites globales abortan la transacción. Máximo 20 000 notas, 100 000 entradas y 256 MiB de contenido. No es sandbox contra cambios concurrentes maliciosos en el filesystem.
- Operaciones bloqueantes fuera del hilo UI, serializadas en el proceso. No se coordina múltiples instancias. El índice puede quedar obsoleto; actualizar tras cambios. No hay cancelación ni progreso granular. Índice contiene texto completo sin cifrado; cambiar carpeta no elimina de forma segura el contenido previo. No usar datos sensibles en pruebas. Sin IA ni llamadas externas.
- La vista de notas no cambia borradores ni cola. Volver permite ver capturas recibidas mientras se consulta el índice.

## Aceptación
- TC-074: seleccionar carpeta de prueba con Markdown en subcarpetas, extensión .MD, PNG y TXT. Actualizar; contar solo Markdown válido.
- TC-075: buscar palabras del título, cuerpo y ruta, con y sin acentos; probar símbolos y consulta vacía.
- TC-076: modificar, añadir, renombrar y eliminar archivos de prueba; actualizar y verificar resultados.
- TC-077: reiniciar; verificar persistencia del índice y del borrador. Cambiar carpeta; no mostrar resultados del workspace anterior.
- TC-078: renombrar temporalmente carpeta indexada y actualizar; verificar error y conservación del índice anterior. Restaurar carpeta.
- TC-079: comprobar que notas originales no cambian durante indexación y que capturas, bandeja, Markdown y atajos siguen funcionando.
- QA: cargo check --manifest-path src-tauri/Cargo.toml; ejecutar scripts/check-foundation.ps1 -SkipInstall (incluye nuevas pruebas Rust). Ejecutar npm run tauri dev.

Commit: `feat(knowledge): index local Markdown and add full-text search`.
