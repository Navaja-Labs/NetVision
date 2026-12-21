# Architecture / Arquitectura

## Español
NetVision separa la recopilación específica de cada plataforma de la lógica del dominio. El crate core debe ser portable y no realizar llamadas al sistema operativo ni operaciones de red.

### Módulos
- **core:** tipos compartidos, validación y errores.
- **platform:** proveedores de interfaces y metadatos específicos del sistema.
- **scanner:** coordinación del descubrimiento con alcance autorizado explícito.
- **wifi:** modelos de observaciones inalámbricas y futuras interfaces de adaptador.
- **identification:** pistas de fabricante/dispositivo respaldadas por evidencia.
- **storage:** contrato de persistencia; SQLite se implementará más adelante.
- **cli:** ejecutable inicial y futura interfaz de diagnóstico.

### Reglas
1. Core no depende de crates de plataforma.
2. Las APIs específicas del sistema permanecen en adaptadores de platform.
3. Los recolectores informan permisos faltantes y capacidades no soportadas.
4. El descubrimiento requiere un alcance autorizado explícito.
5. Las identificaciones incluyen evidencia y confianza.
6. Los datos persistidos requieren reglas de retención y eliminación.

## English
NetVision separates platform-specific collection from domain logic. The core crate must remain portable and perform no OS calls or network I/O.

### Modules
- **core:** shared types, validation, and errors.
- **platform:** OS-specific interface and metadata providers.
- **scanner:** discovery orchestration with an explicit authorized scope.
- **wifi:** wireless observation models and future adapter interfaces.
- **identification:** evidence-backed vendor/device hints.
- **storage:** persistence contract; SQLite comes later.
- **cli:** initial executable and future diagnostic interface.

### Rules
1. Core must not depend on platform crates.
2. OS-specific APIs belong in platform adapters.
3. Collectors clearly report missing permissions and unsupported capabilities.
4. Discovery requires an explicit authorized scope.
5. Identifications include evidence and confidence.
6. Persisted data requires retention and deletion rules.
