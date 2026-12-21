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
- [x] CLI netvision interfaces.
- [ ] Gateway, máscara y rutas por plataforma.
- [ ] Estado real de interfaz por plataforma.

### Etapa 2 — LAN autorizada
- [x] Modelo de alcance IPv4 ordenado y limitado a 4.096 direcciones.
- [x] Pruebas de límites y pertenencia al alcance.
- [ ] Fuente pasiva de vecinos del sistema operativo (ARP/ND).
- [ ] Descubrimiento conservador con consentimiento y pruebas locales.

### Etapa 3 — Wi-Fi
- [x] Modelo de observación Wi-Fi.
- [x] Clasificación de banda cuando se conoce la frecuencia.
- [ ] Recolección nativa de SSID, canal, señal y seguridad en Linux/Windows/macOS.
- [ ] Pruebas con hardware y controladores reales.

### Etapa 4 — Identificación y almacenamiento
- [x] Pistas OUI de demostración con confianza baja y evidencia.
- [x] Almacenamiento SQLite local de observaciones.
- [ ] Base OUI completa, versionada y mantenida.
- [ ] Migraciones, retención configurable y exportación.

### Etapa 5 — Aplicaciones e integraciones
- [ ] GUI de escritorio.
- [ ] Aplicación Android con permisos y APIs oficiales.
- [ ] Presencia PS4 en LAN autorizada mediante métodos documentados.

## English
A stage is complete only when implementation, tests, and documentation are complete.

### Stage 0 — Foundation
- [x] Rust workspace and modular boundaries.
- [x] Shared domain models.
- [x] Bilingual architecture and security documentation.
- [ ] Local validation on every target operating system.

### Stage 1 — Local inventory
- [x] Interface and IPv4/IPv6 enumeration.
- [x] netvision interfaces CLI command.
- [ ] Platform-specific gateway, netmask, and route collection.
- [ ] Actual interface state per platform.

### Stage 2 — Authorized LAN
- [x] Ordered IPv4 scope model capped at 4,096 addresses.
- [x] Scope boundary and membership tests.
- [ ] Passive OS neighbor table source (ARP/ND).
- [ ] Conservative discovery with consent and local tests.

### Stage 3 — Wi-Fi
- [x] Wi-Fi observation model.
- [x] Band classification when frequency is known.
- [ ] Native SSID, channel, signal, and security collection on Linux/Windows/macOS.
- [ ] Testing with real hardware and drivers.

### Stage 4 — Identification and storage
- [x] Demonstration OUI hints with low confidence and evidence.
- [x] Local SQLite observation storage.
- [ ] Complete, versioned, maintained OUI database.
- [ ] Migrations, configurable retention, and export.

### Stage 5 — Applications and integrations
- [ ] Desktop GUI.
- [ ] Android app using official APIs and permissions.
- [ ] Authorized-LAN PS4 presence through documented methods.
