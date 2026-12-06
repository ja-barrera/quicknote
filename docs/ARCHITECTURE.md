# Arquitectura propuesta
Monolito modular. React/TypeScript presenta; comandos IPC invocan casos de uso Rust; dominio sin dependencias de Tauri; adaptadores Windows, Markdown, SQLite y proveedores IA.
## Persistencia
Markdown como fuente de verdad; SQLite para capturas, índices, propuestas y revisiones. Credenciales en almacén seguro del SO. No registrar secretos.
## Flujo
Capturar → persistir → recuperar contexto → proponer → validar → revisar → aplicar → reindexar. Fallos conservan captura y permiten reintento.
## Seguridad
Tratar contenido capturado como datos no confiables. La IA no ejecuta operaciones. Validar rutas dentro del workspace, incluyendo enlaces simbólicos y puntos de reanálisis de Windows; comprobar hash de versión, guardar revisión previa y usar escritura segura con recuperación ante interrupciones. Si cambia la nota, invalidar propuesta y solicitar revisión nueva. Limitar permisos IPC. Enviar solo contexto necesario con consentimiento.
## Proveedores
Contrato común con capacidades declaradas; mock determinista y un proveedor real inicialmente. No asumir paridad de modelos.
## Primer corte
Una captura, una propuesta, un documento. CREATE y APPEND primero; UPDATE después. Sin operaciones sobre múltiples documentos en primera iteración.
