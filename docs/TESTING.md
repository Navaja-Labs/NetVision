# Testing strategy / Estrategia de pruebas

## Español
### Comprobaciones
```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```
Las pruebas unitarias cubrirán parsing, validación, confianza, alcance y errores sin acceso de red. Las pruebas de integración usarán loopback, fixtures sintéticos y redes aisladas; nunca redes ajenas ni rangos públicos. Las pruebas por plataforma cubrirán permisos, adaptadores no compatibles, gateway ausente y respuestas malformadas.

Las pruebas de seguridad verificarán que no se registren secretos, que el alcance no se amplíe silenciosamente y que las operaciones futuras puedan cancelarse y respeten límites. La CI actual revisa formato, tests y Clippy en Ubuntu; se añadirán otras plataformas cuando haya recolectores.

## English
### Checks
```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```
Unit tests cover parsing, validation, confidence, scope, and errors without network access. Integration tests use loopback, synthetic fixtures, and isolated test networks—not third-party networks or public ranges. Platform tests cover permissions, unsupported adapters, missing gateways, and malformed responses.

Security tests verify that secrets are not logged, scope cannot silently expand, and future operations are cancellable and rate-limited. Current CI checks formatting, tests, and Clippy on Ubuntu; other platforms will be added when collectors exist.
