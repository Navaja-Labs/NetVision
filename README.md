# NetVision
**Advanced Network Discovery System**
[Español](#español) | [English](#english)

## Español
NetVision es un proyecto multiplataforma de visibilidad e inventario de redes, desarrollado principalmente en Rust. Ayuda a comprender redes y dispositivos propios o autorizados.

**Estado: desarrollo inicial funcional.** La CLI enumera interfaces locales y sus direcciones IPv4/IPv6 mediante una API multiplataforma de solo lectura. El descubrimiento de otros dispositivos LAN, Wi-Fi, almacenamiento, GUI e integración PS4 aún no están implementados.

### Principios
- Solo redes y dispositivos propios o autorizados.
- Uso defensivo: visibilidad, inventario y diagnóstico.
- Inventario local de solo lectura; no envía paquetes de descubrimiento.
- Sin intrusión, explotación, robo de credenciales, evasión ni interrupción.
- No inventar datos ni confundir observaciones con inferencias.
- Privacidad local y recopilación mínima.

### Compilar y ejecutar
Requiere Rust 1.85 o superior.
```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p netvision-cli -- --help
cargo run -p netvision-cli -- interfaces
```
El comando `interfaces` muestra nombres de interfaces y direcciones IP asignadas. La API no informa de forma portable el estado administrativo/enlace; NetVision muestra `unknown` en vez de inventarlo. Los resultados dependen del sistema, permisos, interfaces virtuales y controladores.
No se escanean hosts remotos ni redes públicas. La banda y canal Wi-Fi requieren datos del adaptador, del sistema o de una interfaz autorizada del router.

Consulta [PROJECT_SCOPE](docs/PROJECT_SCOPE.md), [FEATURES](docs/FEATURES.md), [NON_GOALS](docs/NON_GOALS.md), [SECURITY](docs/SECURITY.md), [PRIVACY](docs/PRIVACY.md), [THREAT_MODEL](docs/THREAT_MODEL.md), [ARCHITECTURE](docs/ARCHITECTURE.md), [DATA_MODEL](docs/DATA_MODEL.md), [PLATFORM_SUPPORT](docs/PLATFORM_SUPPORT.md), [TESTING](docs/TESTING.md), [PS4_INTEGRATION](docs/PS4_INTEGRATION.md), [ROADMAP](docs/ROADMAP.md) y [FAQ](docs/FAQ.md).

Licencia: GNU GPL-3.0-only. Consulta [LICENSE](LICENSE).

## English
NetVision is a cross-platform network visibility and inventory project written primarily in Rust. It helps users understand networks and devices they own or are authorized to manage.

**Status: functional early development.** The CLI enumerates local interfaces and their IPv4/IPv6 addresses through a read-only cross-platform API. Remote LAN device discovery, Wi-Fi collection, storage, GUI, and PS4 integration are not implemented yet.

### Principles
- Owned or explicitly authorized networks and devices only.
- Defensive visibility, inventory, and diagnostics.
- Read-only local inventory; no discovery packets are sent.
- No intrusion, exploitation, credential theft, evasion, or disruption.
- Never fabricate data or confuse observations with inferences.
- Local-first privacy and minimal collection.

### Build and run
Requires Rust 1.85 or newer.
```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p netvision-cli -- --help
cargo run -p netvision-cli -- interfaces
```
The `interfaces` command lists interface names and assigned IP addresses. The API does not portably expose administrative/link state, so NetVision reports `unknown` instead of guessing. Results depend on OS, permissions, virtual interfaces, and drivers.
It does not scan remote hosts or public networks. Wi-Fi band/channel require adapter, OS, or authorized router data.

See [PROJECT_SCOPE](docs/PROJECT_SCOPE.md), [FEATURES](docs/FEATURES.md), [NON_GOALS](docs/NON_GOALS.md), [SECURITY](docs/SECURITY.md), [PRIVACY](docs/PRIVACY.md), [THREAT_MODEL](docs/THREAT_MODEL.md), [ARCHITECTURE](docs/ARCHITECTURE.md), [DATA_MODEL](docs/DATA_MODEL.md), [PLATFORM_SUPPORT](docs/PLATFORM_SUPPORT.md), [TESTING](docs/TESTING.md), [PS4_INTEGRATION](docs/PS4_INTEGRATION.md), [ROADMAP](docs/ROADMAP.md), and [FAQ](docs/FAQ.md).

License: GNU GPL-3.0-only. See [LICENSE](LICENSE).
