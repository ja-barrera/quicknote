# 006 — Persistencia Markdown (POC-006)

Requiere 005.1. Extraer ZIP en la raíz. Ejecutar `npm run tauri dev`.

## Uso
1. Abrir QuickNote, pulsar Carpeta… y seleccionar una carpeta de prueba existente. La ruta se recuerda en workspace.json, dentro de app_config_dir.
2. Escribir título, agregar texto o imagen (o ambos). Resolver las propuestas de reemplazo pendientes.
3. Pulsar Guardar Markdown. Se crea un archivo UTF-8 con un identificador temporal y título saneado, más un PNG junto al Markdown si corresponde. La referencia a la imagen es relativa.
4. Confirmar que aparece el mensaje de éxito y abrir el documento desde el explorador. El borrador se conserva deliberadamente; Vaciar borrador pide confirmación. Guardar de nuevo crea otra nota.

## Seguridad y alcance
El backend obtiene el destino desde la configuración local, comprueba que coincide con el destino mostrado y no admite rutas de salida proporcionadas por el frontend. Los nombres generados no contienen separadores ni nombres reservados. Se valida título, texto (4 MiB), PNG (20 MiB, 16 megapíxeles). Se escriben archivos temporales en el mismo directorio y se publican sin sobrescribir mediante persist_noclobber. Si falla la publicación de la nota tras crear el PNG, se intenta retirar el PNG nuevo. Una interrupción abrupta puede dejar un adjunto huérfano; no hay transacción multiarchivo ni recuperación automática todavía. La carpeta seleccionada y su configuración se consideran confiables; no es un sandbox contra cambios externos maliciosos de rutas. No se modifican notas existentes. No se añade Inbox automáticamente ni se indexan archivos; la edición y el versionado quedan para futuras iteraciones. No se sincroniza ni envía información. Los borradores no guardados siguen en memoria.

## Pruebas manuales
- TC-052 Elegir carpeta, cancelar un cambio y reiniciar; la ruta anterior debe persistir.
- TC-053 Guardar texto con Unicode, saltos y Markdown; revisar archivo.
- TC-054 Guardar solo imagen y texto más imagen; verificar enlace relativo y PNG.
- TC-055 Repetir título y guardar; archivos distintos, ninguno sobrescrito.
- TC-056 Sin título, sin contenido o con cola pendiente; guardar deshabilitado.
- TC-057 Eliminar o renombrar carpeta seleccionada antes de guardar; error visible, borrador intacto.
- TC-058 Guardar y confirmar que el borrador se conserva; vaciar manualmente y comprobar que los archivos permanecen.
- TC-059 Regresión de texto, portapapeles, región, cola, tray y atajos.

## Pruebas automatizadas
`cargo test --manifest-path src-tauri/Cargo.toml` incluye pruebas de escritura sin sobrescribir, validación, imagen y enlaces relativos. Pendientes de ejecución en Windows.

Transpilación sintáctica TSX y pruebas existentes del reducer verificadas localmente. No se dispone de compilador Rust ni entorno Windows en la sesión de preparación.

Commit sugerido: `feat(storage): persist captures as local Markdown notes`

## Resultado de aceptación
Usuario confirmó funcionamiento correcto; TC-052 a TC-059 marcadas como correctas. La ejecución de las pruebas unitarias Rust no fue confirmada por separado.
