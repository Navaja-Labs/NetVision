# Architecture

NetVision separates platform collection from domain logic. The core crate remains portable and performs no operating-system calls or network I/O.

## Crates

- **core:** shared domain types, validation, and errors.
- **platform:** OS-specific interface and metadata providers.
- **scanner:** explicit-scope discovery orchestration.
- **wifi:** wireless observations and adapter-facing models.
- **identification:** evidence-qualified vendor/device hints.
- **storage:** persistence contract; SQLite implementation is a later milestone.
- **cli:** initial executable and future diagnostic interface.

## Dependency rules

1. Core types must not depend on platform crates.
2. Platform-specific APIs stay inside platform adapters.
3. Collectors report missing permissions and unsupported capabilities clearly.
4. Discovery requires an explicit authorized scope.
5. Identifications carry evidence and confidence; never overstate certainty.
6. Stored data must have documented retention and deletion behavior.
