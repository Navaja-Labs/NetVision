# NetVision

**Advanced Network Discovery System**

NetVision is a cross-platform network visibility and inventory project written primarily in Rust. It is intended to help users understand devices and wireless networks they own or are explicitly authorized to manage.

> **Development status: foundation stage.** The repository contains a modular Rust workspace, domain models, documentation, and an informational CLI. Real network collection, Wi-Fi collection, database persistence, desktop/Android interfaces, and PS4 integration are not implemented.

## Project principles

- **Authorization first:** operate only on networks and devices you own or have explicit permission to manage.
- **Defensive purpose:** visibility, inventory, diagnostics, and learning—not intrusion or exploitation.
- **Passive by default:** prefer information provided by the local operating system, wireless adapter, or authorized router.
- **No stealth:** operations must be visible, scoped, documented, and cancellable.
- **Honest results:** distinguish observed facts from inferred vendor/device hints.
- **Privacy:** collect the minimum required data and keep it local by default.
- **Cross-platform:** isolate operating-system-specific code behind platform adapters.

## Documentation

Start here:
- [Project scope and principles](docs/PROJECT_SCOPE.md)
- [Features and planned capabilities](docs/FEATURES.md)
- [Explicit non-goals: what NetVision will not do](docs/NON_GOALS.md)
- [Security and authorized use](docs/SECURITY.md)
- [Privacy and data handling](docs/PRIVACY.md)
- [Threat model](docs/THREAT_MODEL.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Data model](docs/DATA_MODEL.md)
- [Platform support](docs/PLATFORM_SUPPORT.md)
- [Testing strategy](docs/TESTING.md)
- [PS4 integration boundaries](docs/PS4_INTEGRATION.md)
- [Roadmap](docs/ROADMAP.md)
- [FAQ](docs/FAQ.md)
- [Contributing](CONTRIBUTING.md)

## Workspace

| Component | Responsibility |
| --- | --- |
| netvision-core | Shared domain types and validation |
| netvision-platform | Operating-system integration boundaries |
| netvision-scanner | Authorized local-network discovery orchestration |
| netvision-wifi | Wireless observation models |
| netvision-identification | Evidence-based vendor/device hints |
| netvision-storage | Persistence boundary; SQLite planned |
| netvision-cli | Initial command-line entry point |

## Build

Requires Rust 1.85 or newer.

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo run -p netvision-cli
```

The CLI currently reports project status only. It does not scan networks, enumerate nearby Wi-Fi networks, send probes, or control devices.

Wi-Fi band and channel information must come from the wireless adapter, operating system, or an authorized router interface. It cannot be reliably inferred from an IP scan.

## License

NetVision declares GNU GPL version 3 only (GPL-3.0-only). See [LICENSE](LICENSE).
