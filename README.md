# NetVision
**Advanced Network Discovery System**  
[Español](#español) | [English](#english)

## Español
NetVision es un proyecto multiplataforma de visibilidad e inventario de redes, desarrollado principalmente en Rust. Está diseñado para redes y dispositivos propios o cuyo análisis esté autorizado.

**Estado: desarrollo temprano con componentes funcionales.** La CLI enumera interfaces locales y direcciones IPv4/IPv6. El workspace incluye validación acotada de rangos IPv4, modelos Wi-Fi, pistas OUI conservadoras y almacenamiento histórico SQLite. El descubrimiento LAN, la recolección Wi-Fi nativa, la GUI, Android y la integración PS4 todavía no están implementados.

### Componentes actuales
- Inventario local de interfaces mediante API del sistema operativo.
- Validación de IP y rangos IPv4 acotados (máximo 4.096 direcciones); todavía no ejecuta escaneos.
- Modelos Wi-Fi y clasificación de banda a partir de frecuencia reportada; todavía no consulta el adaptador.
- Identificación OUI demostrativa con confianza baja; no identifica modelos ni propietarios y la lista no es completa.
- Historial SQLite local para observaciones que otro componente le entregue.
- CLI para listar interfaces locales.

### Principios
- Solo redes propias o explícitamente autorizadas.
- Visibilidad defensiva, inventario y diagnóstico.
- No inventar datos ni presentar inferencias como hechos.
- Sin intrusión, explotación, robo de credenciales, evasión ni interrupción.
- Privacidad local; no hay telemetría por defecto.

### Compilar y ejecutar
Requiere Rust 1.85 o superior.
```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p netvision-cli -- --help
cargo run -p netvision-cli -- interfaces
```
La enumeración local no escanea hosts remotos ni envía paquetes. El estado del enlace se muestra como desconocido cuando la API portable no lo proporciona. La banda Wi-Fi solo puede clasificarse si el sistema entrega una frecuencia real.

Consulta [alcance](docs/PROJECT_SCOPE.md), [seguridad](docs/SECURITY.md), [privacidad](docs/PRIVACY.md), [arquitectura](docs/ARCHITECTURE.md), [soporte de plataformas](docs/PLATFORM_SUPPORT.md) y [hoja de ruta](docs/ROADMAP.md).

Licencia: GNU GPL-3.0-only. Consulta [LICENSE](LICENSE).

## English
NetVision is a cross-platform network visibility and inventory project written primarily in Rust. It is designed for networks and devices the user owns or is explicitly authorized to assess.

**Status: early development with functional components.** The CLI lists local interfaces and IPv4/IPv6 addresses. The workspace includes bounded IPv4 scope validation, Wi-Fi data models, conservative OUI hints, and local SQLite observation history. LAN discovery, native Wi-Fi collection, GUI, Android, and PS4 integration are not implemented yet.

### Current components
- Local interface inventory through the operating system API.
- Bounded IPv4 range validation (maximum 4,096 addresses); it does not run scans yet.
- Wi-Fi models and band classification from a reported frequency; it does not query the adapter yet.
- Demonstration OUI identification with low confidence; it cannot identify exact models or owners and its list is incomplete.
- Local SQLite history for observations supplied by another component.
- CLI command to list local interfaces.

### Principles
- Owned or explicitly authorized networks only.
- Defensive visibility, inventory, and diagnostics.
- Never fabricate data or present inference as fact.
- No intrusion, exploitation, credential theft, evasion, or disruption.
- Local-first privacy; no telemetry by default.

### Build and run
Requires Rust 1.85 or newer.
```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p netvision-cli -- --help
cargo run -p netvision-cli -- interfaces
```
Local interface enumeration does not scan remote hosts or send packets. Link state is reported as unknown when the portable API does not provide it. Wi-Fi band can only be classified when the system reports an actual frequency.

See the [scope](docs/PROJECT_SCOPE.md), [security](docs/SECURITY.md), [privacy](docs/PRIVACY.md), [architecture](docs/ARCHITECTURE.md), [platform support](docs/PLATFORM_SUPPORT.md), and [roadmap](docs/ROADMAP.md).

License: GNU GPL-3.0-only. See [LICENSE](LICENSE).
