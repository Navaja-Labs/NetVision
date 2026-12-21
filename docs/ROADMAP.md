# Roadmap / Hoja de ruta

## Español
Una etapa se marca completa únicamente cuando implementación, pruebas y documentación están listas.

### Etapa 0 — Base
- [x] Workspace Rust y separación modular.
- [x] Modelos de dominio compartidos.
- [x] Documentación bilingüe de arquitectura y seguridad.
- [ ] Validación local en todos los sistemas objetivo.

### Etapa 1 — Inventario local
- [x] Enumeración de interfaces e IP IPv4/IPv6.
- [x] CLI para listar interfaces.
- [ ] Gateway, máscara y rutas por plataforma.
- [ ] Estado real de interfaz por plataforma.

### Etapa 2 — Visibilidad LAN pasiva
- [x] Lectura de caché ARP/vecinos existente en Linux/macOS/Windows.
- [x] No se envían sondas ni se recorren rangos IP.
- [ ] Pruebas de integración en equipos reales y distintos controladores.

### Etapa 3 — Wi-Fi
- [x] Modelo de observación Wi-Fi con campos opcionales.
- [x] Lectura inicial de conexión activa en Linux/Windows/macOS.
- [ ] Validación con hardware y controladores reales.
- [ ] Mayor cobertura de metadatos por plataforma.

### Etapa 4 — Identificación y almacenamiento
- [x] Pistas OUI demostrativas con confianza baja y evidencia.
- [x] Almacenamiento SQLite local e historial CLI.
- [ ] Base OUI completa, versionada y mantenida.
- [ ] Retención configurable y migraciones formales.

### Etapa 5 — Exportación y aplicaciones
- [x] Exportación CSV/JSON del historial.
- [x] Panel gráfico de escritorio inicial.
- [ ] GUI con filtros, gráficos, detalles e historial integrado.
- [ ] Aplicación Android con APIs oficiales y permisos.
- [ ] Presencia PS4 en LAN autorizada mediante métodos documentados.

## English
A stage is complete only when implementation, tests, and documentation are ready.

### Stage 0 — Foundation
- [x] Rust workspace and modular boundaries.
- [x] Shared domain models.
- [x] Bilingual architecture and security documentation.
- [ ] Local validation on every target OS.

### Stage 1 — Local inventory
- [x] Interface and IPv4/IPv6 enumeration.
- [x] Interface listing CLI.
- [ ] Platform-specific gateway, netmask, and routes.
- [ ] Actual interface state per platform.

### Stage 2 — Passive LAN visibility
- [x] Read existing ARP/neighbor cache on Linux/macOS/Windows.
- [x] No probes or IP-range traversal.
- [ ] Integration testing on real systems and drivers.

### Stage 3 — Wi-Fi
- [x] Wi-Fi observation model with optional fields.
- [x] Initial active-connection metadata on Linux/Windows/macOS.
- [ ] Hardware and driver validation.
- [ ] Broader per-platform metadata coverage.

### Stage 4 — Identification and storage
- [x] Demonstration OUI hints with low confidence and evidence.
- [x] Local SQLite storage and CLI history.
- [ ] Complete, versioned, maintained OUI database.
- [ ] Configurable retention and formal migrations.

### Stage 5 — Export and applications
- [x] CSV/JSON history export.
- [x] Initial desktop dashboard.
- [ ] GUI filters, charts, details, and integrated history.
- [ ] Android app using official APIs and permissions.
- [ ] Authorized-LAN PS4 presence through documented methods.
