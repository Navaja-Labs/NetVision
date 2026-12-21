# Roadmap

A stage is complete only when implementation, tests, and documentation are present.

## Stage 0 — Foundation (current)
- [x] Rust workspace and crate boundaries
- [x] Shared domain models
- [x] CLI status command
- [x] Architecture and security documentation
- [ ] Validate on a local Rust toolchain

## Stage 1 — Local system inventory
- [ ] Linux interface provider
- [ ] Windows interface provider
- [ ] IPv4/IPv6 address and default-route reporting
- [ ] Permission and unsupported-capability reporting

## Stage 2 — Authorized LAN inventory
- [ ] Explicit scope validation and safeguards
- [ ] Conservative discovery strategy
- [ ] Hostname and MAC enrichment where locally available
- [ ] Synthetic and local-fixture tests

## Stage 3 — Wi-Fi analysis
- [ ] Linux and Windows wireless metadata adapters
- [ ] Band, channel, signal, and security reporting
- [ ] Document hardware/driver limitations

## Stage 4 — Identification and storage
- [ ] Maintained OUI data source
- [ ] Evidence-based device hints
- [ ] SQLite schema and migrations
- [ ] Local retention and deletion controls

## Stage 5 — Applications and integrations
- [ ] Desktop application
- [ ] Android application with Rust core integration
- [ ] PS4 presence detection on the authorized LAN
- [ ] Investigate documented, authorized console integration options
