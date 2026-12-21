# Platform support / Compatibilidad de plataformas

## Español
La compatibilidad depende del sistema operativo, adaptador, controlador, API y permisos.

| Plataforma | Objetivo | Estado |
| --- | --- | --- |
| Linux (CachyOS y otras distribuciones) | Inventario local y metadatos Wi-Fi | No implementado |
| Windows 10/11 | Inventario y metadatos WLAN | No implementado |
| Android | Interfaz móvil y metadatos permitidos | No implementado |
| PS4 | Presencia/estado en LAN autorizada | No implementado |

**Linux:** se priorizarán interfaces documentadas y no se exigirá root para inventario básico cuando sea posible.

**Windows:** se usarán APIs documentadas de red y WLAN; los adaptadores pueden exponer datos diferentes.

**Android:** permisos, versión del sistema y fabricante afectan la disponibilidad de datos Wi-Fi. La app explicará los permisos y respetará las restricciones.

**PS4:** solo métodos documentados y autorizados; nunca se eludirán autenticación o emparejamiento.

Cada recolector informará si está disponible, no soportado, sin permisos, temporalmente no disponible o fallido. Nunca inventará datos.

## English
Support depends on the operating system, adapter, driver, API, and permissions.

| Platform | Goal | Status |
| --- | --- | --- |
| Linux (CachyOS and other distributions) | Local inventory and Wi-Fi metadata | Not implemented |
| Windows 10/11 | Inventory and WLAN metadata | Not implemented |
| Android | Mobile UI and permitted metadata | Not implemented |
| PS4 | Presence/status on authorized LAN | Not implemented |

**Linux:** prefer documented interfaces and avoid requiring root for basic inventory where possible.

**Windows:** use documented networking and WLAN APIs; adapters may expose different data.

**Android:** permissions, OS version, and vendor behavior affect Wi-Fi visibility. Explain permissions and respect restrictions.

**PS4:** use documented and authorized methods only; never bypass authentication or pairing.

Each collector reports available, unsupported, permission denied, temporarily unavailable, or failed. Never fabricate missing data.
