# Testing strategy / Estrategia de pruebas
## Español
Ejecuta:
```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```
Las pruebas cubren parsing IP, validación de confianza/alcance, enumeración local y consistencia de direcciones. La prueba del proveedor consulta únicamente interfaces del propio equipo: no escanea hosts, no envía paquetes y no requiere conectividad externa. CI ejecuta formato, tests y Clippy en Linux, Windows y macOS.
Las futuras pruebas de descubrimiento usarán loopback, fixtures sintéticos y redes aisladas; nunca redes ajenas ni rangos públicos. Ejecuta los comandos en cada sistema objetivo: CI no sustituye la validación con adaptadores reales.
## English
Run:
```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```
Tests cover IP parsing, confidence/scope validation, local enumeration, and address consistency. The provider test queries only the machine's own interfaces: it does not scan hosts, send packets, or require external connectivity. CI runs formatting, tests, and Clippy on Linux, Windows, and macOS.
Future discovery tests will use loopback, synthetic fixtures, and isolated test networks—not third-party networks or public ranges. Run these checks on every target OS; CI does not replace validation with real adapters.
