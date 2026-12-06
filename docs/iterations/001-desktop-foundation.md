# Iteración 001 — Atajo global y ventana flotante

Estado: funcionamiento general validado por el usuario en Windows; resultados individuales no comunicados.

## Aplicación
Detener `npm run tauri dev`, extraer el ZIP en la raíz del repositorio y aceptar reemplazos.
Ejecutar `npm run build`, `cargo check --manifest-path src-tauri/Cargo.toml` y `npm run tauri dev`.
Cargo resolverá el plugin nuevo y actualizará Cargo.lock localmente. No se modifican dependencias npm.

## Pruebas definidas (sin registro individual)
- [ ] TC-001 Inicio sin ventana.
- [ ] TC-002 Ctrl+Shift+N desde otra aplicación muestra QuickNote.
- [ ] TC-003 Permanece encima de ventanas normales.
- [ ] TC-004 Repetir el atajo oculta la ventana.
- [ ] TC-005 Esc oculta la ventana.
- [ ] TC-006 Botón × y Alt+F4 ocultan sin terminar el proceso.
- [ ] TC-007 El borrador permanece al ocultar y volver a mostrar.
- [ ] TC-008 El campo de texto recibe el foco al abrir.
- [ ] TC-009 Diez ciclos de apertura/cierre sin duplicados.
- [ ] TC-010 Sin errores en consola.

## Limitaciones
Sin persistencia, IA ni bandeja del sistema. Terminar con Ctrl+C en la terminal.
El atajo puede estar ocupado por otro programa; si falla el registro, se detiene el inicio y Cargo muestra el error.
Se asume la plantilla estándar Tauri 2 React TS con quicknote_lib en main.rs. Cargo.toml se reemplaza con una reconstrucción de esa plantilla.
No se ha compilado en Windows. No se incluye Cargo.lock porque debe resolverse sobre el existente.

## Commit sugerido
`feat(desktop): implement global shortcut and capture window`

Referencias: https://v2.tauri.app/plugin/global-shortcut/ y https://v2.tauri.app/develop/configuration-files/
