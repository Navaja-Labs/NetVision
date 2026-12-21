# NetVision
**Advanced Network Discovery System**  
[Español](#español) | [English](#english)

## Español
NetVision es una herramienta de visibilidad e inventario para Windows y Linux de redes locales, desarrollada en Rust. Está pensada para redes propias o cuyo acceso esté autorizado.

**Estado: desarrollo temprano con funciones locales operativas.** Incluye inventario de interfaces, lectura pasiva de la caché ARP/vecinos del sistema, metadatos de la conexión Wi-Fi activa, historial SQLite local, pistas OUI conservadoras, exportación CSV/JSON y un primer panel gráfico.

### Funciones
- **Interfaces:** nombres, direcciones IPv4/IPv6, MAC, tipo de conexión (Ethernet/Wi-Fi), estado y velocidad negociada cuando el sistema la informa.
- **Estado de red:** comando `status` para consultar interfaces, gateway predeterminado y DNS.
- **Monitor de tráfico:** comando `monitor` para ver tasas locales de descarga/subida por interfaz en tiempo real; redibuja una tabla fija en la terminal e incluye Mbps, KB/s y MB/s.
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

En Linux, NetVision usa `ip`, `/proc/net/dev`, `iw` y `ethtool` opcional. En Windows consulta adaptadores y contadores mediante PowerShell, Wi-Fi mediante `netsh wlan` y vecinos mediante `arp -a`. `monitor` calcula tasas usando contadores locales del sistema, actualiza la misma pantalla e informa Mbps, KB/s y MB/s; no realiza una prueba de velocidad de Internet. La disponibilidad depende del controlador y permisos.

### Seguridad y privacidad
- Solo redes propias o explícitamente autorizadas.
- Solo lectura de metadatos locales y cachés del sistema.
- Sin sondeos, explotación, robo de credenciales, evasión ni interrupción.
- Sin telemetría ni servicios en la nube.
- Los datos ausentes se muestran como no disponibles; no se inventan.

Consulta los documentos de alcance, seguridad, privacidad, arquitectura, soporte y hoja de ruta en docs/.

Licencia: GNU GPL-3.0-only.

## English
NetVision is a Windows and Linux local network visibility and inventory tool written in Rust. It is intended for networks the user owns or is authorized to access.

**Status: early development with operational local features.** It includes interface inventory, passive reads of the OS ARP/neighbor cache, active Wi-Fi connection metadata, local SQLite history, conservative OUI hints, CSV/JSON export, and an initial desktop dashboard.

### Features
- **Interfaces:** OS-reported names, IPv4/IPv6 addresses, MAC address, connection type (Ethernet/Wi-Fi), state, and negotiated link rate when available.
- **Network status:** `status` displays interfaces, default gateway, and DNS information.
- **Traffic monitor:** `monitor` displays live local download/upload rates per interface, redraws one fixed terminal table, and shows Mbps, KB/s, and MB/s.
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

On Linux, NetVision uses `ip`, `/proc/net/dev`, `iw`, and optional `ethtool`. On Windows it queries adapters and counters through PowerShell, Wi-Fi through `netsh wlan`, and neighbors through `arp -a`. `monitor` calculates rates from local OS counters, refreshes the same screen, and reports Mbps, KB/s, and MB/s; it is not an internet speed test. Availability depends on drivers and permissions.

### Security and privacy
- Owned or explicitly authorized networks only.
- Read-only local metadata and operating-system caches.
- No probing, exploitation, credential theft, evasion, or disruption.
- No telemetry or cloud services.
- Missing data is reported as unavailable, never fabricated.

See the documentation in docs/ for scope, security, privacy, architecture, platform support, and roadmap.

License: GNU GPL-3.0-only.


**Nota / Note:** MAC vendor hints identify only the registered manufacturer prefix. They do not reveal geographic location, device owner, or exact model. macOS is not a current target; Windows and Linux are the supported development targets.
