# 008 — Persistent Capture Inbox
Requiere 007 validada. Fase 1: Capture Engine. SQLite mediante rusqlite 0.32.1 con bundled; ejecutar `cargo check --manifest-path src-tauri/Cargo.toml` una vez para actualizar Cargo.lock antes de ejecutar el quality gate con --locked.

## Diseño
- `domain/capture.rs`: borrador serializable, límites y reglas. `persistence/inbox.rs`: repositorio SQLite y comandos IPC restringidos a main; operaciones de disco fuera del hilo de UI.
- Base `captures.sqlite3` en app_local_data_dir, independiente de la carpeta Markdown. Migración 001 transaccional y rechazo de versiones futuras. SQLite synchronous FULL. No requiere servidor ni conexión.
- `active_draft`: una instantánea automática de título, texto, adjunto y cola FIFO. React serializa las escrituras y conserva la última pendiente en caso de error; permite reintentar. Recuperación inicial antes de montar UI de captura. No se persiste el aviso transitorio de cola llena ni la carpeta (ya tiene su propia configuración).
- `captures`: copias explícitas e independientes del borrador. Identificador incremental, fecha UTC, título, vista previa, cantidad de imágenes y payload. Paginación de 30; cargar solo en borrador vacío, eliminar explícitamente y sin afectar Markdown. Guardar copia no limpia borrador. No se registra procedencia original por fragmento aún.
- Formato interno JSON/Base64, no es formato final de notas. Límite agregado serializado 64 MiB, texto 4 MiB, 120 caracteres de título, hasta 9 imágenes (1 activa + 8 pendientes), 20 MiB PNG / 16 MP individual. Se valida Base64 y cabecera PNG; el guardado Markdown conserva su decodificación completa. Un exceso se reporta y mantiene la última instantánea confirmada. Reduce imágenes y reintenta.
- El guardado automático se inicia tras actualizar React, no antes de entregar la captura nativa. Cerrar abruptamente antes de confirmación puede perder cambios recientes. Esperar estado guardado antes de salir. No se intercepta la salida del tray. No se soporta concurrencia entre instancias de QuickNote; usar una instancia. SQLite no cifra los datos ni ofrece borrado seguro; no capturar secretos. El crecimiento de la bandeja y la eficiencia de snapshots grandes se revisarán en fases posteriores. Los adjuntos huérfanos Markdown siguen siendo deuda técnica.

## Resultado de validación
El usuario confirmó la implementación; TC-066 a TC-073 marcadas correctas, sin observaciones.

## Validación manual (carpeta de prueba)
- TC-066: escribir título/texto, importar imagen, esperar estado guardado, salir desde tray y reiniciar. Comparar todo.
- TC-067: cuatro capturas consecutivas, esperar guardado, reiniciar y revisar orden FIFO y aceptación/rechazo.
- TC-068: abrir Bandeja, guardar copia incluso sin título y con imágenes pendientes. Reiniciar, comprobar listado y vista previa.
- TC-069: resolver cola, vaciar borrador, esperar guardado, cargar copia. Intentar cargar con borrador no vacío (bloqueado).
- TC-070: eliminar una copia tras confirmación; verificar que el borrador y Markdown no cambian. Reiniciar y verificar eliminación lógica.
- TC-071: vaciar borrador, esperar guardado, reiniciar. No debe reaparecer contenido previo.
- TC-072: provocar fallo de guardado (por ejemplo texto >4 MiB), comprobar aviso, reducir contenido y verificar recuperación; no realizar pruebas con datos personales.
- TC-073: regresión de capturas y guardado Markdown; ejecutar quality gate después de actualizar Cargo.lock.

Commit: `feat(capture): add SQLite draft recovery and persistent inbox`.
