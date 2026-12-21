# NetVision
**Advanced Network Discovery System**  
[Español](#español) | [English](#english)

## Español
NetVision es una herramienta multiplataforma de visibilidad e inventario de redes locales, desarrollada en Rust. Está pensada para redes propias o cuyo acceso esté autorizado.

**Estado: desarrollo temprano con funciones locales operativas.** Incluye inventario de interfaces, lectura pasiva de la caché ARP/vecinos del sistema, metadatos de la conexión Wi-Fi activa, historial SQLite local, pistas OUI conservadoras, exportación CSV/JSON y un primer panel gráfico.

### Funciones
- **Interfaces:** nombres, direcciones IPv4/IPv6, MAC, tipo de conexión (Ethernet/Wi-Fi), estado y velocidad de enlace negociada cuando Linux la informa.
- **Dispositivos:** lectura de la tabla de vecinos existente del sistema operativo. No hace ping, no sondea equipos ni inicia escaneos.
- **Wi-Fi:** metadatos de la conexión actual mediante comandos nativos de solo lectura. Los campos no proporcionados quedan como no disponibles.
- **Historial:** observaciones locales guardadas en SQLite en ~/.netvision/history.sqlite3 (Windows: perfil del usuario).
- **Identificación:** pistas OUI de baja confianza; no determina modelo ni propietario.
- **Exportación:** CSV y JSON del historial.
- **Escritorio:** panel inicial para interfaces, Wi-Fi y dispositivos en caché.

### Uso
Requiere Rust 1.85 o superior.
```bash
cargo run -p netvision-cli -- --help
cargo run -p netvision-cli -- interfaces
cargo run -p netvision-cli -- devices
cargo run -p netvision-cli -- wifi
cargo run -p netvision-cli -- history
cargo run -p netvision-cli -- export --format json --output netvision-history.json
cargo run -p netvision-cli -- export --format csv --output netvision-history.csv
cargo run -p netvision-desktop
```

En Linux, NetVision usa `ip` para interfaces y vecinos, `iw` para metadatos Wi-Fi y `ethtool` opcional para velocidad Ethernet. La tasa Wi-Fi es la tasa PHY de transmisión, no la velocidad real de Internet. En Windows se usa netsh wlan y arp -a. En macOS se consultan utilidades locales del sistema. La disponibilidad depende del sistema, controlador y permisos.

### Seguridad y privacidad
- Solo redes propias o explícitamente autorizadas.
- Solo lectura de metadatos locales y cachés del sistema.
- Sin sondeos, explotación, robo de credenciales, evasión ni interrupción.
- Sin telemetría ni servicios en la nube.
- Los datos ausentes se muestran como no disponibles; no se inventan.

Consulta los documentos de alcance, seguridad, privacidad, arquitectura, soporte y hoja de ruta en docs/.

Licencia: GNU GPL-3.0-only.

## English
NetVision is a cross-platform local network visibility and inventory tool written in Rust. It is intended for networks the user owns or is authorized to access.

**Status: early development with operational local features.** It includes interface inventory, passive reads of the OS ARP/neighbor cache, active Wi-Fi connection metadata, local SQLite history, conservative OUI hints, CSV/JSON export, and an initial desktop dashboard.

### Features
- **Interfaces:** OS-reported names, IPv4/IPv6 addresses, MAC address, connection type (Ethernet/Wi-Fi), state, and negotiated link rate when Linux reports it.
- **Devices:** reads the operating system's existing neighbor table. It does not ping, probe, or initiate host scans.
- **Wi-Fi:** current connection metadata through native read-only commands. Fields not provided by the OS remain unavailable.
- **History:** local SQLite observations at ~/.netvision/history.sqlite3 (Windows: user profile).
- **Identification:** low-confidence OUI hints; no exact model or owner identification.
- **Export:** CSV and JSON history export.
- **Desktop:** initial dashboard for interfaces, Wi-Fi, and cached devices.

### Usage
Requires Rust 1.85 or newer.
```bash
cargo run -p netvision-cli -- --help
cargo run -p netvision-cli -- interfaces
cargo run -p netvision-cli -- devices
cargo run -p netvision-cli -- wifi
cargo run -p netvision-cli -- history
cargo run -p netvision-cli -- export --format json --output netvision-history.json
cargo run -p netvision-cli -- export --format csv --output netvision-history.csv
cargo run -p netvision-desktop
```

On Linux, NetVision uses `ip` for interfaces and neighbors, `iw` for Wi-Fi metadata, and optional `ethtool` for Ethernet link rate. The Wi-Fi value is the transmit PHY rate, not actual internet throughput. Windows uses netsh wlan and arp -a. macOS reads local system utilities. Availability depends on OS, driver, and permissions.

### Security and privacy
- Owned or explicitly authorized networks only.
- Read-only local metadata and operating-system caches.
- No probing, exploitation, credential theft, evasion, or disruption.
- No telemetry or cloud services.
- Missing data is reported as unavailable, never fabricated.

See the documentation in docs/ for scope, security, privacy, architecture, platform support, and roadmap.

License: GNU GPL-3.0-only.


**Nota / Note:** MAC vendor hints identify only the registered manufacturer prefix. They do not reveal geographic location, device owner, or exact model. Other operating systems currently report these new link fields as unavailable until their native collectors are added.
