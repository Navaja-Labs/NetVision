# NetVision

**Advanced Network Discovery System**

NetVision is a cross-platform network visibility project written primarily in Rust. It is designed to help people understand and inventory devices and wireless networks they own or are explicitly authorized to manage.

**Status: early development.** This repository contains the Rust workspace foundation and module contracts. Active network discovery, Wi-Fi collection, persistent storage, desktop/Android UI, and PS4 integration are not implemented yet.

## Principles

- Authorized networks and devices only.
- Passive, read-only collection by default.
- Separate observed facts from inferred identification hints.
- Keep platform-specific collection behind small interfaces.
- Keep inventory data local by default and minimize collected data.

## Workspace

| Component | Responsibility |
| --- | --- |
| netvision-core | Shared domain types |
| netvision-platform | OS and network-interface abstraction |
| netvision-scanner | Authorized LAN discovery orchestration |
| netvision-wifi | Wireless observation models |
| netvision-identification | Evidence-based vendor/device hints |
| netvision-storage | Persistence boundary; SQLite planned |
| netvision-cli | Initial command-line entry point |

See docs/ARCHITECTURE.md, docs/SECURITY.md, and docs/ROADMAP.md.

## Build

Requires Rust 1.85 or newer.

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo run -p netvision-cli
```

The CLI currently reports project status only. It does not scan networks, enumerate nearby Wi-Fi networks, send probes, or control devices.

Wi-Fi band/channel data must come from the wireless adapter, operating system, or an authorized router API. It cannot be reliably inferred from an IP scan.

## License

GNU GPL v3.0 only. See LICENSE.
