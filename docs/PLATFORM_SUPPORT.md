# Platform support / Compatibilidad de plataformas

## Español
La compatibilidad depende del sistema operativo, adaptador, controlador, herramientas instaladas y permisos.

| Plataforma | Interfaces | Vecinos pasivos | Wi-Fi activo | Escritorio |
| --- | --- | --- | --- | --- |
| Linux | Sí | ip neigh | iw | eframe |
| Windows 10/11 | Sí | arp -a | netsh wlan | eframe |
| macOS | Sí | arp -an | Utilidad Airport del sistema (puede variar) | eframe |
| Android | Futuro adaptador | No implementado | No implementado | No implementado |
| PS4 | No aplica | No implementado | No implementado | No implementado |

Los vecinos proceden exclusivamente de la caché local del sistema. Puede estar vacía o incompleta si el sistema todavía no ha aprendido direcciones. No se ejecuta descubrimiento activo. El proveedor Wi-Fi informa únicamente campos que el sistema expone; frecuencia, seguridad o señal pueden no estar disponibles.

## English
Support depends on OS, adapter, driver, installed utilities, and permissions.

| Platform | Interfaces | Passive neighbors | Active Wi-Fi | Desktop |
| --- | --- | --- | --- | --- |
| Linux | Yes | ip neigh | iw | eframe |
| Windows 10/11 | Yes | arp -a | netsh wlan | eframe |
| macOS | Yes | arp -an | System Airport utility (availability may vary) | eframe |
| Android | Future adapter | Not implemented | Not implemented | Not implemented |
| PS4 | N/A | Not implemented | Not implemented | Not implemented |

Neighbor entries come exclusively from the local OS cache. The table may be empty or incomplete until the OS learns addresses. No active discovery is performed. Wi-Fi reports only fields exposed by the OS; frequency, security, or signal may be unavailable.
