# Features

This document distinguishes implemented foundations from planned functionality. A roadmap checkbox is not a claim that a feature already works.

## Current foundation

| Capability | Status |
| --- | --- |
| Rust workspace and modular crates | Implemented |
| Shared IP/interface/device data types | Implemented |
| Explicit IPv4 scope data type | Implemented |
| Wi-Fi observation data types | Implemented |
| Confidence-qualified identification hint | Implemented |
| Platform-provider interface contract | Implemented |
| Storage interface contract | Implemented |
| Informational CLI | Implemented |
| Automated Rust CI workflow | Added; execution still needs verification |

## Planned capabilities

### Local system inventory
- Network interface names and status.
- IPv4 and IPv6 addresses.
- Default gateway and route information.
- Clear permission and unsupported-platform diagnostics.

### Local network inventory
- Explicitly selected local network scope.
- Device observations from authorized local sources.
- Hostname and MAC information where legitimately available.
- Last-seen timestamps and change history.

### Wi-Fi analysis
- Nearby network names where broadcast and exposed by the OS.
- 2.4 GHz, 5 GHz, and 6 GHz band classification when available.
- Channel, signal strength, and advertised security mode.
- Clear explanation when adapter/driver/OS limitations prevent collection.

### Identification
- Vendor hints from maintained OUI data.
- Evidence and confidence shown alongside every inference.
- No unsupported claim of exact device model.

### Storage
- Local SQLite database.
- Schema migrations.
- Export, retention, and deletion controls.

### Applications
- Desktop UI after the Rust engine is stable.
- Android interface using supported platform APIs and shared Rust logic.
- Optional, documented PS4 presence/status integration.

## Feature acceptance rule

A feature is not complete until it has implementation, tests, documentation, error handling, and a clear statement of required permissions and platform limitations.
