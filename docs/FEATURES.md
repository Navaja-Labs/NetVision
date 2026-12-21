# Features / Funcionalidades

## Español

Este documento distingue la base implementada de las funciones planeadas. Que una función aparezca en la hoja de ruta no significa que ya funcione.

### Base actual
| Capacidad | Estado |
| --- | --- |
| Workspace Rust modular | Implementado |
| Modelos IP, interfaz y dispositivo | Implementados |
| Tipo de alcance IPv4 explícito | Implementado |
| Modelos de observación Wi-Fi | Implementados |
| Pistas de identificación con confianza | Implementadas |
| Contratos de plataforma y almacenamiento | Implementados |
| CLI informativa | Implementada |
| CI de Rust | Configurada; falta verificar su ejecución |

### Funciones planeadas
- **Inventario local:** interfaces, estado, IPv4/IPv6, gateway y rutas.
- **Inventario LAN:** alcance local explícito, observaciones, hostname/MAC cuando estén disponibles e historial.
- **Análisis Wi-Fi:** SSID, bandas 2.4/5/6 GHz, canal, señal y seguridad, según soporte del adaptador.
- **Identificación:** datos OUI mantenidos, evidencia y confianza; sin inventar modelos exactos.
- **Almacenamiento:** SQLite local, migraciones, exportación, retención y eliminación.
- **Aplicaciones:** escritorio, Android con núcleo Rust compartido e integración opcional de presencia/estado de PS4.

### Regla de aceptación
Una función no se considera terminada hasta contar con implementación, pruebas, documentación, manejo de errores y explicación de permisos y limitaciones.

## English

This document separates implemented foundations from planned capabilities. A roadmap item is not a claim that the feature already works.

### Current foundation
| Capability | Status |
| --- | --- |
| Modular Rust workspace | Implemented |
| IP, interface, and device models | Implemented |
| Explicit IPv4 scope type | Implemented |
| Wi-Fi observation models | Implemented |
| Confidence-qualified identification hints | Implemented |
| Platform and storage contracts | Implemented |
| Informational CLI | Implemented |
| Rust CI | Configured; execution still needs verification |

### Planned capabilities
- **Local inventory:** interfaces, status, IPv4/IPv6, gateway, and routes.
- **LAN inventory:** explicit local scope, observations, available hostname/MAC enrichment, and history.
- **Wi-Fi analysis:** SSID, 2.4/5/6 GHz bands, channel, signal, and security, subject to adapter support.
- **Identification:** maintained OUI data, evidence, and confidence; no fabricated exact models.
- **Storage:** local SQLite, migrations, export, retention, and deletion.
- **Applications:** desktop, Android with shared Rust core, and optional PS4 presence/status integration.

### Acceptance rule
A feature is not complete until implementation, tests, documentation, error handling, and clear permission/platform-limit explanations are provided.
