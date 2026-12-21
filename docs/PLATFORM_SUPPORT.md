# Platform support

Platform support is capability-based. A feature is available only when the operating system, adapter, driver, API, and permissions expose the required information.

## Planned targets

| Platform | Planned role | Current status |
| --- | --- | --- |
| Linux (CachyOS and other distributions) | First implementation target for local inventory and Wi-Fi metadata | Not implemented |
| Windows 10/11 | Local inventory and supported wireless metadata | Not implemented |
| Android | Mobile interface and permitted device/network metadata | Not implemented |
| PS4 | Optional presence/status integration on the user's authorized LAN | Not implemented |

## Linux

The implementation should prefer documented system interfaces and avoid requiring root for basic read-only inventory. Some wireless details may require additional permissions or NetworkManager/wireless tooling.

## Windows

Use documented Windows networking and WLAN APIs. Do not assume every adapter reports identical channel, band, or signal information.

## Android

Android restricts access to nearby Wi-Fi information and network identifiers. Runtime permissions, OS version, location-related requirements, and device vendor behavior can affect availability. The app must explain permissions and respect platform restrictions.

## Capability reporting

Each collector should report one of:
- Supported and available.
- Unsupported by this platform or adapter.
- Permission denied.
- Temporarily unavailable.
- Failed with a diagnostic error.

Never substitute guessed data for unavailable information.
