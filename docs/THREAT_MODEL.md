# Threat model / Modelo de amenazas

## Español

### Activos que proteger
- Topología e inventario de la red local.
- MAC, hostnames, SSID y asignaciones IP.
- Metadatos del router y del sistema.
- Base de datos e informes exportados.
- Integridad del ejecutable y de las actualizaciones.

### Límites de confianza
- Proceso NetVision ↔ APIs del sistema operativo.
- NetVision ↔ router local o fuente autorizada de metadatos.
- NetVision ↔ base SQLite local.
- NetVision ↔ futuras interfaces de escritorio/Android.
- NetVision ↔ futura integración PS4.

### Riesgos y mitigaciones
| Riesgo | Mitigación |
| --- | --- |
| Escaneo sin permiso | Alcance explícito y confirmación |
| Filtración en logs | Anonimización y registros mínimos |
| Identificación incorrecta | Evidencia, confianza y valores desconocidos |
| Datos OS/router malformados | Validación y manejo de errores |
| Exposición de la base de datos | Almacenamiento local, permisos y eliminación |
| Dependencia o actualización maliciosa | Revisión, versiones bloqueadas y CI |
| Tráfico excesivo | Diseño pasivo, opción explícita, límites y cancelación |
| Desviación hacia uso ofensivo | Aplicar NON_GOALS.md en revisiones |

### Requisitos
No incluir secretos en código, pruebas ni logs. No requerir privilegios sin justificación. No realizar escaneos ocultos ni ampliar el alcance automáticamente. Toda operación de red debe mostrar objetivo, propósito y estado.

## English

### Assets to protect
- Local network topology and device inventory.
- MAC addresses, hostnames, SSIDs, and IP assignments.
- Router and operating-system metadata.
- Local database and exported reports.
- Integrity of the executable and updates.

### Trust boundaries
- NetVision process ↔ operating-system APIs.
- NetVision ↔ local router or authorized metadata source.
- NetVision ↔ local SQLite database.
- NetVision ↔ future desktop/Android interfaces.
- NetVision ↔ future PS4 integration.

### Risks and mitigations
| Risk | Mitigation |
| --- | --- |
| Unauthorized scanning | Explicit scope and confirmation |
| Log disclosure | Redaction and minimal logging |
| Incorrect identification | Evidence, confidence, and unknown values |
| Malformed OS/router data | Validation and error handling |
| Database exposure | Local storage, permissions, and deletion |
| Malicious dependency/update | Review, locked versions, and CI |
| Excessive traffic | Passive-first design, opt-in, limits, and cancellation |
| Offensive feature creep | Enforce NON_GOALS.md during review |

### Requirements
Do not put secrets in source, tests, or logs. Do not require unnecessary privileges. Do not perform hidden scans or automatically broaden scope. Every network operation must expose its target, purpose, and status.
