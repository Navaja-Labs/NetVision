# NetVision

**Advanced Network Discovery System**

[Español](#español) | [English](#english)

---

## Español

NetVision es un proyecto multiplataforma de visibilidad e inventario de redes, desarrollado principalmente en Rust. Su propósito es ayudar a los usuarios a comprender los dispositivos y las redes inalámbricas que poseen o que están autorizados a administrar.

**Estado: etapa inicial de desarrollo.** El repositorio contiene la base del workspace Rust, modelos de dominio, contratos modulares y documentación. El escaneo real, la recopilación Wi-Fi, la persistencia, las interfaces gráficas y la integración con PS4 todavía no están implementados.

### Principios
- Solo redes y dispositivos propios o autorizados.
- Uso defensivo: visibilidad, inventario y diagnóstico.
- Recopilación pasiva y de solo lectura por defecto.
- Sin funciones de intrusión, explotación, robo de credenciales, evasión ni interrupción.
- Diferenciar datos observados de inferencias.
- Privacidad local y recopilación mínima.

### Documentación
Consulta [PROJECT_SCOPE](docs/PROJECT_SCOPE.md), [FEATURES](docs/FEATURES.md), [NON_GOALS](docs/NON_GOALS.md), [SECURITY](docs/SECURITY.md), [PRIVACY](docs/PRIVACY.md), [THREAT_MODEL](docs/THREAT_MODEL.md), [ARCHITECTURE](docs/ARCHITECTURE.md), [DATA_MODEL](docs/DATA_MODEL.md), [PLATFORM_SUPPORT](docs/PLATFORM_SUPPORT.md), [TESTING](docs/TESTING.md), [PS4_INTEGRATION](docs/PS4_INTEGRATION.md), [ROADMAP](docs/ROADMAP.md) y [FAQ](docs/FAQ.md).

### Compilar
Requiere Rust 1.85 o superior.

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo run -p netvision-cli
```

La CLI actual solo muestra el estado del proyecto. Todavía no escanea redes, enumera redes Wi-Fi cercanas, envía sondas ni controla dispositivos.

La banda y el canal Wi-Fi deben obtenerse del adaptador inalámbrico, del sistema operativo o de una interfaz autorizada del router; no se deducen de un escaneo IP.

### Licencia
GNU GPL versión 3 únicamente (GPL-3.0-only). Consulta [LICENSE](LICENSE).

---

## English

NetVision is a cross-platform network visibility and inventory project written primarily in Rust. Its purpose is to help users understand devices and wireless networks they own or are explicitly authorized to manage.

**Status: early development.** This repository contains the Rust workspace foundation, domain models, modular contracts, and documentation. Actual network discovery, Wi-Fi collection, persistence, graphical interfaces, and PS4 integration are not implemented yet.

### Principles
- Owned or explicitly authorized networks and devices only.
- Defensive use: visibility, inventory, and diagnostics.
- Passive, read-only collection by default.
- No intrusion, exploitation, credential theft, evasion, or disruption features.
- Distinguish observed facts from inferences.
- Local-first privacy and minimal data collection.

### Documentation
See [PROJECT_SCOPE](docs/PROJECT_SCOPE.md), [FEATURES](docs/FEATURES.md), [NON_GOALS](docs/NON_GOALS.md), [SECURITY](docs/SECURITY.md), [PRIVACY](docs/PRIVACY.md), [THREAT_MODEL](docs/THREAT_MODEL.md), [ARCHITECTURE](docs/ARCHITECTURE.md), [DATA_MODEL](docs/DATA_MODEL.md), [PLATFORM_SUPPORT](docs/PLATFORM_SUPPORT.md), [TESTING](docs/TESTING.md), [PS4_INTEGRATION](docs/PS4_INTEGRATION.md), [ROADMAP](docs/ROADMAP.md), and [FAQ](docs/FAQ.md).

### Build
Requires Rust 1.85 or newer.

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo run -p netvision-cli
```

The current CLI only reports project status. It does not scan networks, enumerate nearby Wi-Fi networks, send probes, or control devices.

Wi-Fi band and channel data must come from the wireless adapter, operating system, or an authorized router interface; they cannot be inferred from an IP scan.

### License
GNU GPL version 3 only (GPL-3.0-only). See [LICENSE](LICENSE).
