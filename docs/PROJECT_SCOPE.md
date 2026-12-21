# Project scope

## Mission

NetVision is a defensive network visibility and inventory tool. It aims to make the user's own local network easier to understand: which interfaces are active, what local addresses are configured, which devices are visible through authorized sources, and what wireless environment the adapter can report.

## Intended users

- Home users managing their own home network.
- Administrators and technicians with permission to manage a network.
- Developers and learners studying networking through safe, local test environments.

## In-scope outcomes

1. Report local network interfaces and assigned IP addresses.
2. Report default gateway and routing information where the OS exposes it.
3. Build an inventory of devices visible on an explicitly authorized local network.
4. Enrich inventory with hostname and MAC/vendor information only when available from legitimate local sources.
5. Display nearby Wi-Fi metadata exposed by the adapter/OS: SSID, band, channel, signal, and security.
6. Store user-approved inventory history locally.
7. Provide clear diagnostics about permissions and unsupported hardware.
8. Detect the presence of the user's own devices, including a PS4, using documented and authorized methods.

## Operating boundaries

- The operator must own the target network/device or have explicit permission.
- The default behavior is read-only and passive.
- Any future active discovery must be opt-in, clearly described, limited to a declared scope, rate-limited, and cancellable.
- No data should be sent to a remote service by default.
- Results must disclose uncertainty and missing data.

## Out of scope

See [NON_GOALS.md](NON_GOALS.md). NetVision is not intended to break into networks, bypass authentication, intercept private communications, or compromise devices.
