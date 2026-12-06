# 007 — Foundation Stabilization
Requiere 006 validada. Entrega sin modificaciones al código de producción ni nuevas dependencias.

## Ejecución
Desde la raíz, con QuickNote detenido: `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\check-foundation.ps1`. El parámetro Bypass afecta solo al proceso invocado. Si ya se instalaron las dependencias, agregar `-SkipInstall`. El script falla en el primer comando con código distinto de cero. Requiere Cargo.lock generado por la compilación anterior y package-lock.json. No ejecuta la aplicación ni toca la carpeta de conocimiento. npm ci reinstala node_modules.

## Evidencia y salida
Las entregas 001–004, 005.1 y 006 fueron confirmadas por el usuario; 005 tuvo un defecto de cola corregido en 005.1. TC-052–059 correctas según el formulario. No inferir resultados individuales de pruebas anteriores ni compatibilidad universal. Las pruebas de TypeScript del reducer (original y ampliadas) se ejecutaron en Linux con tsc y Node; Windows, cargo check/test y el build completo quedan pendientes. Formateo y clippy son diagnósticos opcionales: existe deuda de formato y no se exige cero warnings aún.

## Regresión manual (usar carpeta temporal)
- TC-060: iniciar oculto; abrir/cerrar con atajo, Esc y tray; salir y reiniciar.
- TC-061: capturar texto seleccionado desde Bloc de notas; importar texto e imagen desde portapapeles; verificar que este no cambia.
- TC-062: cuatro regiones consecutivas; comprobar FIFO, aceptar/rechazar/quitar; cancelar otra captura.
- TC-063: seleccionar carpeta temporal; guardar texto y PNG; repetir título; verificar archivos y referencias; reiniciar y comprobar carpeta recordada.
- TC-064: renombrar carpeta temporal y probar guardado; verificar error y conservación del borrador; restaurar carpeta.
- TC-065: probar conflicto de atajo y escalado/múltiples monitores si disponibles; documentar limitaciones.

Cierre de Fase 0: checks obligatorios exitosos, TC-060–064 correctas, TC-065 registrado (incluidos casos no aplicables), riesgos aceptados. No equivale al MVP terminado. Commit: `test(foundation): consolidate regression checks and phase zero exit criteria`.

## Validación final
Usuario confirmó QA-001 y TC-060–065 correctas, sin observaciones. Fase 0 cerrada.
