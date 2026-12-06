# Fase 0 — Fundamentos
Estado: implementación funcional validada por usuario; cierre de calidad pendiente de iteración 007.

| PoC | Entrega | Evidencia |
|---|---|---|
| 001 Atajos | 001 | Confirmación de usuario |
| 002 Ventana flotante | 001 | Confirmación de usuario |
| 005 Tray | 002 | Confirmación de usuario |
| Portapapeles | 003 | Confirmación de usuario |
| 003 Texto seleccionado | 004 | Confirmación de usuario, compatibilidad variable |
| 004 Región | 005 / 005.1 | Corrección de cola validada |
| 006 Markdown | 006 | TC-052–059 correctas |

Ver `iterations/007-foundation-stabilization.md` para el procedimiento de cierre. No se afirma que todos los casos individuales anteriores hayan sido ejecutados. Edición externa, revisión y detección de conflictos de documentos se posponen a la fase de gestión de conocimiento.

## Riesgos pendientes
- UI Automation no universal; alternativa manual de portapapeles. Conflictos con atajos fijos; sin timeout propio de captura nativa.
- Captura regional de un monitor, espera heurística de ocultación; verificar DPI y contenido protegido.
- Borradores y cola en memoria, máximo una imagen activa y ocho pendientes; no hay recuperación de sesión.
- Markdown y PNG no son una transacción multiarchivo: posible adjunto huérfano ante interrupción. No se actualizan documentos existentes. Rutas no constituyen sandbox frente a cambios externos maliciosos.
- Sin mediciones verificadas de consumo o latencia; sin pruebas E2E de Windows automatizadas.

## Siguiente fase (propuesta)
008: bandeja de capturas persistente y recuperación de borradores; persistir texto, imagen y metadatos antes de procesamiento. SQLite para estado interno, Markdown continúa como fuente de verdad de notas. Migraciones y pruebas de recuperación. 009: gestión e indexación de documentos Markdown, búsqueda textual. Después: proveedor IA simulado y real, propuestas estructuradas y revisión segura. No introducir actualización de notas sin detección de conflictos y revisión previa.
