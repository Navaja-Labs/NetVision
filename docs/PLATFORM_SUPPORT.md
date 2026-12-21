# Platform support / Compatibilidad de plataformas

## Español

NetVision prioriza dos plataformas: **Windows 10/11 y Linux**. macOS no forma parte de los objetivos actuales. Los datos dependen del controlador, la herramienta nativa disponible y los permisos del usuario.

| Plataforma | Interfaces | Estado/MAC/tipo/velocidad | Vecinos pasivos | Wi-Fi activo | Escritorio |
| --- | --- | --- | --- | --- | --- |
| Linux | Sí | Parcial: `ip`, `iw`, `ethtool` opcional | Sí, caché del sistema | Sí, mediante `iw` | Sí |
| Windows 10/11 | Sí | Recolector inicial con PowerShell `Get-NetAdapter` | Sí, caché ARP/IPv6 | Sí, mediante `netsh wlan` | Sí |
| macOS | No objetivo actual | No objetivo actual | No objetivo actual | No objetivo actual | No objetivo actual |
| Android | Futuro, no implementado | No implementado | No implementado | No implementado | No implementado |

La velocidad reportada es la velocidad negociada del enlace cuando el sistema la expone; no es una medición de velocidad de Internet. La velocidad PHY Wi-Fi tampoco equivale al rendimiento útil real.

Los vecinos proceden exclusivamente de la caché local del sistema. Puede estar vacía o incompleta. NetVision no envía sondas ni recorre rangos IP para descubrir dispositivos.

## English

NetVision focuses on two platforms: **Windows 10/11 and Linux**. macOS is not a current target. Available data depends on drivers, native utilities, and user permissions.

| Platform | Interfaces | State/MAC/type/rate | Passive neighbors | Active Wi-Fi | Desktop |
| --- | --- | --- | --- | --- | --- |
| Linux | Yes | Partial: `ip`, `iw`, optional `ethtool` | Yes, OS cache | Yes, via `iw` | Yes |
| Windows 10/11 | Yes | Initial PowerShell `Get-NetAdapter` collector | Yes, ARP/IPv6 cache | Yes, via `netsh wlan` | Yes |
| macOS | Not a current target | Not a current target | Not a current target | Not a current target | Not a current target |
| Android | Future, not implemented | Not implemented | Not implemented | Not implemented | Not implemented |

Reported link speed is the negotiated link rate when exposed by the OS; it is not an internet speed test. Wi-Fi PHY rate is also not equivalent to real-world throughput.

Neighbor observations come exclusively from the local OS cache, which may be empty or incomplete. NetVision does not send probes or traverse IP ranges to discover devices.
