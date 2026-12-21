# Data model / Modelo de datos

## Español
Este documento describe registros conceptuales previstos; la persistencia aún no está implementada.

### Interfaz de red
Nombre/identificador, estado, direcciones IP y tipo/MTU opcionales.

### Observación de dispositivo
Dirección IP, MAC y hostname opcionales, fecha/hora, fuente y metadatos de calidad.

### Observación Wi-Fi
SSID opcional, banda 2.4/5/6 GHz o desconocida, canal, señal dBm, seguridad, fecha y adaptador de origen.

### Pista de identificación
Etiqueta, confianza de 0 a 100, evidencias, fuente/versión de datos y fecha de inferencia.

### Calidad de datos
Los datos faltantes permanecen desconocidos. Un prefijo de fabricante no demuestra un modelo exacto; un hostname no demuestra propiedad o identidad. Las observaciones deben distinguirse de las inferencias.

### Base de datos
SQLite local está planeado. Antes de completar el backend se diseñarán esquema, migraciones, retención, copias, exportación y eliminación.

## English
This document describes planned conceptual records; persistence is not implemented yet.

### Network interface
Name/identifier, operational state, IP addresses, and optional type/MTU.

### Device observation
IP address, optional MAC and hostname, timestamp, source, and quality metadata.

### Wi-Fi observation
Optional SSID, 2.4/5/6 GHz or unknown band, channel, signal in dBm, security, timestamp, and source adapter.

### Identification hint
Label, confidence from 0 to 100, evidence, data source/version, and inference timestamp.

### Data quality
Missing data stays unknown. A vendor prefix does not prove an exact model; a hostname does not prove ownership or identity. Raw observations must remain distinct from inferences.

### Database
Local SQLite is planned. Schema, migrations, retention, backups, export, and deletion must be designed before the backend is complete.
