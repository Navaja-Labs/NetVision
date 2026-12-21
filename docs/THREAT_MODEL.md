# Threat model

## Assets to protect

- Local network topology and device inventory.
- MAC addresses, hostnames, SSIDs, and IP assignments.
- Router and platform metadata.
- Local database and exported reports.
- Integrity of the NetVision executable and updates.

## Trust boundaries

- NetVision process ↔ operating system APIs.
- NetVision ↔ local router or network metadata sources.
- NetVision ↔ local SQLite database.
- NetVision ↔ optional future desktop/Android UI.
- NetVision ↔ optional future PS4 integration.

## Main risks

| Risk | Mitigation |
| --- | --- |
| User scans a network without permission | Explicit authorization scope and clear confirmation |
| Inventory leaks through logs | Redaction and minimal logging |
| Incorrect device identification | Evidence and confidence; preserve unknown values |
| Malformed OS/router data | Validate inputs and handle errors |
| Database disclosure | Local storage, restrictive file permissions, deletion controls |
| Malicious dependency or update | Dependency review, locked versions, CI, signed/reproducible release process where practical |
| Excessive network traffic | Passive-first design, opt-in probes, rate limits, cancellation |
| Feature creep into offensive use | Enforce NON_GOALS.md during design and code review |

## Security requirements

- No secrets in source code, tests, or logs.
- No privileged operation unless essential and clearly explained.
- No hidden background scanning.
- No automatic scanning of external/public address ranges.
- Network operations must expose target, purpose, and status.
- Errors must fail closed rather than silently broadening scope.
