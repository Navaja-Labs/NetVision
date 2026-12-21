# Contributing

- Keep changes focused and modular.
- Do not add functionality intended for networks or devices without authorization.
- Prefer passive, read-only collection and document any active network traffic.
- Never claim exact device identification from weak signals.
- Keep platform-specific code out of netvision-core.

Before submitting:

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Describe platforms, permissions, tests, and security implications. Never post private IP/MAC inventories, credentials, or personal network data in issues.
