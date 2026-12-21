# Roadmap / Hoja de ruta

## Español
Una etapa solo se completa cuando existen implementación, pruebas y documentación.

### Etapa 0 — Base
- [x] Workspace Rust y separación modular.
- [x] Modelos de dominio compartidos.
- [x] CLI informativa.
- [x] Documentación de arquitectura y seguridad.
- [ ] Validar con Rust localmente.

### Etapa 1 — Inventario local
- [ ] Proveedor de interfaces Linux.
- [ ] Proveedor de interfaces Windows.
- [ ] Direcciones IPv4/IPv6 y gateway.
- [ ] Diagnóstico de permisos y capacidades no soportadas.

### Etapa 2 — LAN autorizada
- [ ] Validación de alcance explícito.
- [ ] Descubrimiento conservador.
- [ ] Hostname y MAC cuando estén disponibles.
- [ ] Pruebas sintéticas y locales.

### Etapa 3 — Wi-Fi
- [ ] Adaptadores Linux y Windows.
- [ ] Banda, canal, señal y seguridad.
- [ ] Documentar limitaciones de hardware/controladores.

### Etapa 4 — Identificación y almacenamiento
- [ ] Fuente OUI mantenida.
- [ ] Pistas basadas en evidencia.
- [ ] Esquema y migraciones SQLite.
- [ ] Retención y eliminación local.

### Etapa 5 — Aplicaciones e integraciones
- [ ] Aplicación de escritorio.
- [ ] Android con núcleo Rust.
- [ ] Detección de presencia PS4 en LAN autorizada.
- [ ] Investigar integraciones documentadas y autorizadas.

## English
A stage is complete only when implementation, tests, and documentation are present.

### Stage 0 — Foundation
- [x] Rust workspace and modular boundaries.
- [x] Shared domain models.
- [x] Informational CLI.
- [x] Architecture and security documentation.
- [ ] Validate with a local Rust toolchain.

### Stage 1 — Local inventory
- [ ] Linux interface provider.
- [ ] Windows interface provider.
- [ ] IPv4/IPv6 addresses and gateway.
- [ ] Permission and unsupported-capability diagnostics.

### Stage 2 — Authorized LAN
- [ ] Explicit scope validation.
- [ ] Conservative discovery.
- [ ] Hostname and MAC when available.
- [ ] Synthetic and local tests.

### Stage 3 — Wi-Fi
- [ ] Linux and Windows adapters.
- [ ] Band, channel, signal, and security.
- [ ] Document hardware/driver limitations.

### Stage 4 — Identification and storage
- [ ] Maintained OUI source.
- [ ] Evidence-based hints.
- [ ] SQLite schema and migrations.
- [ ] Local retention and deletion.

### Stage 5 — Applications and integrations
- [ ] Desktop application.
- [ ] Android with Rust core.
- [ ] PS4 presence detection on authorized LAN.
- [ ] Investigate documented, authorized integrations.
