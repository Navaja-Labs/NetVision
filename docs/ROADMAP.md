# Roadmap / Hoja de ruta

## Español
Una etapa se marca completa únicamente cuando implementación, pruebas y documentación están listas. Objetivos actuales: Windows 10/11 y Linux. macOS queda fuera del alcance actual.

### Etapa 0 — Base
- [x] Workspace Rust y separación modular.
- [x] Modelos de dominio compartidos.
- [x] Documentación bilingüe de arquitectura y seguridad.
- [ ] Validación local en Windows y Linux.

### Etapa 1 — Inventario local
- [x] Enumeración de interfaces e IP IPv4/IPv6.
- [x] CLI para listar interfaces.
- [x] Recolector inicial de estado, MAC, medio y velocidad de adaptador en Linux/Windows.
- [ ] Gateway, máscara, DNS y rutas por plataforma.
- [ ] Clasificación más precisa de interfaces virtuales y físicas.

### Etapa 2 — Visibilidad LAN pasiva
- [x] Lectura de caché ARP/vecinos existente en Linux y Windows.
- [x] No se envían sondas ni se recorren rangos IP.
- [ ] Pruebas de integración en equipos reales y distintos controladores.
- [ ] Mejorar hostname y fabricante con fuentes locales documentadas.

### Etapa 3 — Wi-Fi
- [x] Modelo de observación Wi-Fi con campos opcionales.
- [x] Lectura inicial de conexión activa en Linux/Windows.
- [ ] Validación con hardware y controladores reales.
- [ ] Banda, frecuencia y canal consistentes en Windows.
- [ ] Seguridad, señal y tasa PHY cuando el sistema las exponga.

### Etapa 4 — Monitor e identificación
- [x] Pistas OUI demostrativas con confianza baja y evidencia.
- [ ] Clasificación conservadora de categorías de dispositivo.
- [ ] Monitor local de bytes enviados/recibidos y latencia.
- [ ] Gateway, DNS y estado de conectividad.
- [ ] Mapa visual de dispositivos observados.

### Etapa 5 — Historial y aplicaciones
- [x] Almacenamiento SQLite e historial básico.
- [x] Exportación CSV/JSON del historial.
- [x] Panel gráfico de escritorio inicial.
- [ ] Gráficas, filtros y detalles integrados.
- [ ] Retención configurable y migraciones formales.
- [ ] Aplicación Android futura, reutilizando el núcleo Rust cuando sea viable.

## English
A stage is complete only when implementation, tests, and documentation are ready. Current targets: Windows 10/11 and Linux. macOS is out of current scope.

### Stage 0 — Foundation
- [x] Rust workspace and modular boundaries.
- [x] Shared domain models.
- [x] Bilingual architecture and security documentation.
- [ ] Local validation on Windows and Linux.

### Stage 1 — Local inventory
- [x] Interface and IPv4/IPv6 enumeration.
- [x] Interface listing CLI.
- [x] Initial adapter state, MAC, medium, and link-rate collectors on Linux/Windows.
- [ ] Platform-specific gateway, netmask, DNS, and routes.
- [ ] More accurate physical/virtual interface classification.

### Stage 2 — Passive LAN visibility
- [x] Read existing ARP/neighbor cache on Linux and Windows.
- [x] No probes or IP-range traversal.
- [ ] Integration testing on real systems and drivers.
- [ ] Improve hostname and vendor hints with documented local sources.

### Stage 3 — Wi-Fi
- [x] Wi-Fi observation model with optional fields.
- [x] Initial active-connection metadata on Linux/Windows.
- [ ] Hardware and driver validation.
- [ ] Consistent Windows band, frequency, and channel reporting.
- [ ] Security, signal, and PHY rate when exposed by the OS.

### Stage 4 — Monitoring and identification
- [x] Demonstration OUI hints with low confidence and evidence.
- [ ] Conservative device-category classification.
- [ ] Local transmitted/received byte and latency monitor.
- [ ] Gateway, DNS, and connectivity status.
- [ ] Visual map of observed devices.

### Stage 5 — History and applications
- [x] SQLite storage and basic history.
- [x] CSV/JSON history export.
- [x] Initial desktop dashboard.
- [ ] Integrated charts, filters, and details.
- [ ] Configurable retention and formal migrations.
- [ ] Future Android app reusing the Rust core where viable.
