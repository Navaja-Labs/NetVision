# Privacy and data handling / Privacidad y tratamiento de datos

## Español

### Principio predeterminado
NetVision debe procesar el inventario localmente. Las funciones principales no requieren telemetría, analítica, cuenta, nube ni base de datos remota.

### Datos que podrían procesarse
Según las funciones activadas y los permisos:
- Nombres y estado de interfaces.
- Direcciones IPv4/IPv6 locales y gateway.
- Direcciones IP y MAC de dispositivos.
- Hostnames.
- SSID, canales, bandas, señal y seguridad Wi-Fi.
- Marcas de tiempo y evidencia de identificación.

Los identificadores de red y SSID pueden revelar información del hogar; deben tratarse como datos privados.

### Límites de recopilación
- Recopilar solo los campos necesarios para la función activada.
- No recopilar contenido de paquetes, mensajes, historial de navegación, credenciales ni archivos ajenos.
- No transmitir inventarios fuera del dispositivo por defecto.
- Informar claramente antes de cualquier exportación, sincronización o servicio remoto futuro.

### Almacenamiento y retención
La base planeada es SQLite local. Antes de implementarla se definirán los datos guardados, su finalidad, retención, exportación, eliminación, copias de seguridad y migraciones.

### Registros y reportes
Los logs deben evitar MAC completas, SSID, hostnames e inventarios IP privados salvo que el usuario solicite expresamente un diagnóstico exportable. Los paquetes de soporte deben permitir anonimización.

### Control del usuario
El usuario debe poder desactivar la recopilación, borrar el historial y eliminar exportaciones. Estos controles son requisito para las funciones persistentes.

## English

### Default position
NetVision should process inventory locally. Core functionality does not require telemetry, analytics, an account, cloud services, or a remote database.

### Data that may be processed
Depending on enabled features and permissions:
- Interface names and status.
- Local IPv4/IPv6 addresses and gateway details.
- Device IP and MAC addresses.
- Hostnames.
- Wi-Fi SSIDs, channels, bands, signal levels, and security.
- Timestamps and identification evidence.

Network identifiers and SSIDs can reveal household information and must be treated as private data.

### Collection limits
- Collect only fields needed by the enabled feature.
- Do not collect packet payloads, message contents, browsing history, credentials, or unrelated files.
- Do not transmit inventories off-device by default.
- Clearly disclose any future export, synchronization, or remote service.

### Storage and retention
The planned database is local SQLite. Before implementation, define stored fields, purpose, retention, export, deletion, backups, and migrations.

### Logs and reports
Logs should avoid full MAC addresses, SSIDs, hostnames, and private IP inventories unless the user explicitly requests a diagnostic export. Support bundles should provide redaction.

### User control
Users must be able to disable collection, clear history, and delete exports. These controls are release requirements for persistent features.
