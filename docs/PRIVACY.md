# Privacy and data handling

## Default position

NetVision should process network inventory locally. No telemetry, analytics, cloud upload, account, or remote database is required for core functionality.

## Data that may be handled

Depending on enabled features and platform permissions:
- Interface names and operational state.
- Local IPv4/IPv6 addresses and gateway details.
- Device IP and MAC addresses.
- Hostnames.
- Wi-Fi SSIDs, channels, bands, signal levels, and security descriptions.
- Observation timestamps and evidence used for identification hints.

Network identifiers and SSIDs can reveal personal or household information. Treat them as private data.

## Collection limits

- Collect only fields needed for the feature the user enabled.
- Do not collect packet payloads, message contents, browsing history, credentials, or unrelated device files.
- Do not transmit inventory data off-device by default.
- Clearly disclose any future export, synchronization, or remote service before it is used.

## Storage and retention

The planned database is local SQLite. Before implementation, define:
- What is stored and why.
- How long observations are retained.
- How users inspect, export, and delete records.
- Whether database backups contain sensitive identifiers.
- How schema migrations preserve user data.

## Logs and bug reports

Logs should avoid full MAC addresses, SSIDs, hostnames, and private IP inventories unless the user explicitly requests a diagnostic export. Provide redaction in support bundles.

## User control

Users should be able to disable collection, clear history, and remove exported data. Privacy controls are a release requirement for persistent inventory features.
