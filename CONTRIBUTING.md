# Contributing / Cómo contribuir

## Español
Gracias por contribuir a NetVision.

### Antes de contribuir
- Mantén los cambios enfocados y modulares.
- No agregues funciones para acceder a redes o dispositivos sin autorización.
- Prefiere recopilación pasiva y de solo lectura; documenta cualquier tráfico activo.
- No afirmes modelos exactos a partir de señales débiles.
- Mantén el código específico de cada sistema fuera de netvision-core.
- Respeta docs/NON_GOALS.md, docs/SECURITY.md y docs/PRIVACY.md.

### Comprobaciones
```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```
Describe plataformas, permisos, pruebas e implicaciones de seguridad. No publiques inventarios IP/MAC privados, credenciales ni datos personales de red en issues.

## English
Thank you for contributing to NetVision.

### Before contributing
- Keep changes focused and modular.
- Do not add features for accessing networks or devices without authorization.
- Prefer passive, read-only collection; document active traffic.
- Do not claim exact models from weak signals.
- Keep platform-specific code out of netvision-core.
- Follow docs/NON_GOALS.md, docs/SECURITY.md, and docs/PRIVACY.md.

### Checks
```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```
Describe platforms, permissions, tests, and security implications. Do not post private IP/MAC inventories, credentials, or personal network data in issues.
