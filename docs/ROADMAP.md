# Roadmap / Hoja de ruta
## Español
Una etapa solo se completa cuando existen implementación, pruebas y documentación.
### Etapa 0 — Base
- [x] Workspace Rust y separación modular.
- [x] Modelos de dominio compartidos.
- [x] CLI informativa.
- [x] Documentación de arquitectura y seguridad.
- [ ] Validación local en todos los sistemas objetivo.
### Etapa 1 — Inventario local
- [x] Enumeración multiplataforma de interfaces locales.
- [x] Direcciones IPv4/IPv6 asignadas.
- [x] CLI `netvision interfaces`.
- [x] Pruebas de enumeración y validación de direcciones.
- [x] Estado desconocido explícito cuando la API no informa el estado del enlace.
- [ ] Gateway y tabla de rutas por plataforma.
- [ ] Diagnósticos específicos de permisos/capacidades.
### Etapa 2 — LAN autorizada
- [ ] Validación de alcance explícito.
- [ ] Descubrimiento conservador.
- [ ] Hostname y MAC cuando estén disponibles.
- [ ] Pruebas sintéticas y locales.
### Etapa 3 — Wi-Fi
- [ ] Adaptadores Linux y Windows.
- [ ] Banda, canal, señal y seguridad.
- [ ] Limitaciones de hardware/controladores.
### Etapa 4 — Identificación y almacenamiento
- [ ] Fuente OUI mantenida.
- [ ] Pistas basadas en evidencia.
- [ ] Esquema/migraciones SQLite y retención local.
### Etapa 5 — Aplicaciones e integraciones
- [ ] Escritorio, Android y presencia PS4 en LAN autorizada.
## English
A stage is complete only when implementation, tests, and documentation are present.
### Stage 0 — Foundation
- [x] Rust workspace and modular boundaries.
- [x] Shared domain models.
- [x] Informational CLI.
- [x] Architecture and security documentation.
- [ ] Local validation on all target operating systems.
### Stage 1 — Local inventory
- [x] Cross-platform local interface enumeration.
- [x] Assigned IPv4/IPv6 addresses.
- [x] `netvision interfaces` CLI command.
- [x] Enumeration and address-validation tests.
- [x] Explicit unknown link state when the API does not report it.
- [ ] Gateway and routing table per platform.
- [ ] Platform-specific permission/capability diagnostics.
### Stage 2 — Authorized LAN
- [ ] Explicit scope validation.
- [ ] Conservative discovery.
- [ ] Hostname and MAC when available.
- [ ] Synthetic and local tests.
### Stage 3 — Wi-Fi
- [ ] Linux and Windows adapters.
- [ ] Band, channel, signal, and security.
- [ ] Hardware/driver limitations.
### Stage 4 — Identification and storage
- [ ] Maintained OUI source.
- [ ] Evidence-based hints.
- [ ] SQLite schema/migrations and local retention.
### Stage 5 — Applications and integrations
- [ ] Desktop, Android, and authorized-LAN PS4 presence.
