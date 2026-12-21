# Data model

This document describes the intended conceptual records. It is not a promise that database persistence is implemented.

## Network interface

- Interface identifier/name.
- Operational state.
- Assigned IP addresses.
- Optional interface type and MTU when supported.

## Device observation

- IP address.
- Optional MAC address.
- Optional hostname.
- Observation timestamp.
- Source of observation.
- Confidence/quality metadata where relevant.

## Wi-Fi observation

- Optional SSID.
- Band: 2.4 GHz, 5 GHz, 6 GHz, or unknown.
- Optional channel.
- Optional signal level in dBm.
- Optional security description.
- Observation timestamp and source adapter.

## Identification hint

- Label, such as vendor name or broad device category.
- Confidence score from 0 to 100.
- Evidence list.
- Source/version of the identification data.
- Timestamp of inference.

## Data quality rules

- Missing information remains null/unknown; never fabricate values.
- A vendor prefix is not proof of a specific product.
- A hostname is not proof of device ownership or identity.
- Store observation time separately from inference time.
- Keep raw observations distinguishable from derived hints.

## Database direction

SQLite is planned for local persistence. Schema versioning, migrations, retention, backup, export, and deletion behavior must be designed before the backend is considered complete.
