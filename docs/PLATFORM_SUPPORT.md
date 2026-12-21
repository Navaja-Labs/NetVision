# Platform support / Compatibilidad de plataformas
## Español
La compatibilidad depende del sistema operativo, adaptador, controlador, API y permisos.
| Plataforma | Inventario local de interfaces | Estado |
| --- | --- | --- |
| Linux (CachyOS y otras distribuciones) | Sí, getifaddrs | Implementado; pendiente validación local |
| Windows 10/11 | Sí, getifaddrs | Implementado; pendiente validación local |
| macOS | Sí, getifaddrs | Implementado; pendiente validación local |
| Android | Adaptador específico futuro | No implementado |
| PS4 | Presencia/estado en LAN autorizada | No implementado |
El proveedor obtiene nombres y direcciones IPv4/IPv6 que reporta el sistema. La API portable no expone consistentemente el estado administrativo/del enlace, así que se representa como desconocido. La disponibilidad depende del sistema y permisos.
El inventario local no escanea otros equipos ni envía sondas. Los errores se devuelven; nunca se inventan datos. PS4: solo métodos documentados y autorizados; nunca eludir autenticación o emparejamiento.
## English
Support depends on OS, adapter, driver, API, and permissions.
| Platform | Local interface inventory | Status |
| --- | --- | --- |
| Linux (CachyOS and other distributions) | Yes, getifaddrs | Implemented; local validation pending |
| Windows 10/11 | Yes, getifaddrs | Implemented; local validation pending |
| macOS | Yes, getifaddrs | Implemented; local validation pending |
| Android | Future platform-specific adapter | Not implemented |
| PS4 | Presence/status on authorized LAN | Not implemented |
The provider retrieves interface names and IPv4/IPv6 addresses reported by the OS. The portable API does not consistently expose administrative/link state, so it is represented as unknown. Availability depends on OS and permissions.
Local inventory does not scan other devices or send probes. Errors are returned, never fabricated. PS4 support is limited to documented and authorized methods; authentication and pairing are never bypassed.
