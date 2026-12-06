# Iteración 002 — System Tray (POC-005)

Base: iteración 001 validada por el usuario. El usuario confirmó que la implementación funciona correctamente en Windows. No se recibió un desglose individual de pruebas.

## Cambios
- Activar la feature `tray-icon` de Tauri; no se agregan paquetes npm.
- Registrar un icono propio embebido (32 × 32 RGBA) y menú nativo desde Rust.
- Clic izquierdo: mostrar y enfocar la ventana. Clic derecho: menú Abrir captura, Ocultar ventana y Salir de QuickNote.
- Salir usa `AppHandle::exit(0)`; no confundir con ocultar la ventana. El borrador en memoria se pierde al salir.
- El atajo y el comportamiento de cierre de la iteración 001 se conservan.
- No se agrega configuración ni persistencia todavía. No se requieren permisos IPC nuevos.

## Aplicación
Detener QuickNote, extraer el ZIP en la raíz con reemplazo y ejecutar `npm run tauri dev`.
Cargo resolverá las dependencias y actualizará Cargo.lock. Si Windows oculta el icono, buscarlo en la flecha de iconos ocultos.

## Pruebas de aceptación pendientes
- [ ] TC-011 Arranque oculto; aparece un icono de QuickNote y la consola informa System tray initialized.
- [ ] TC-012 Clic izquierdo abre y enfoca la ventana; repetir no la oculta.
- [ ] TC-013 Clic derecho muestra el menú sin abrir la ventana.
- [ ] TC-014 Abrir captura muestra la ventana; Ocultar ventana la oculta.
- [ ] TC-015 Escribir texto, ocultar desde menú y abrir; el borrador permanece.
- [ ] TC-016 Esc, × y Ctrl+Shift+N conservan su comportamiento anterior.
- [ ] TC-017 Salir de QuickNote desde el menú termina quicknote.exe y elimina el icono, incluso con ventana oculta.
- [ ] TC-018 Reiniciar y comprobar que el atajo vuelve a funcionar y no queda un icono duplicado.

## Límites y comprobaciones
No compilado ni ejecutado en Windows en el entorno de entrega. No incluye Cargo.lock, que se actualiza localmente. El icono se incrusta como bytes RGBA, no requiere un decodificador ni archivos externos al ejecutar.

Referencia: https://v2.tauri.app/learn/system-tray/

Commit: `feat(desktop): add system tray and native exit menu`
