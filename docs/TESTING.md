# Testing strategy

## Required checks

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Unit tests

Test parsing, validation, confidence bounds, scope ordering, serialization, and error handling without network access.

## Integration tests

Use loopback, synthetic fixtures, and isolated test networks. Tests must not depend on scanning unrelated networks or public IP ranges.

## Platform tests

Run platform-specific collectors on the operating systems they target. Tests should cover missing permissions, unsupported adapters, absent gateway data, and malformed system responses.

## Privacy and security tests

- Verify that secrets are not logged.
- Verify that target scope cannot silently expand.
- Verify cancellation and rate-limit behavior for any future active discovery.
- Verify deletion and retention behavior once persistence exists.

## CI

GitHub Actions currently checks formatting, tests, and Clippy on Ubuntu. Additional platform runners should be added when platform collectors are implemented.
