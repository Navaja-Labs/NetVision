# Security and authorized use

NetVision is intended for visibility and inventory on networks the operator owns or is explicitly authorized to manage.

## Required safeguards

- Keep discovery restricted to an explicit target scope.
- Prefer passive operating-system and router metadata.
- Any future active probes must be opt-in, documented, rate-limited, and cancellable.
- Do not add credential guessing, exploitation, stealth, evasion, persistence, or unauthorized access features.
- Avoid collecting payload contents or unnecessary personal data.
- Redact private network details from logs, screenshots, bug reports, and test fixtures.

## Identification

MAC vendor information, hostnames, and protocol hints are incomplete and can be misleading. Reports must distinguish observed facts from inferred hints.

## Platform permissions

Wi-Fi visibility and interface metadata vary by operating system, adapter, driver, and permission level. Unsupported or denied operations must be reported clearly.
