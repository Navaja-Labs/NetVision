# Architecture / Arquitectura

## Español
NetVision separa la recopilación específica de cada plataforma de la lógica del dominio. Core permanece portable y no realiza operaciones de red.

### Módulos
- **core:** tipos compartidos y validación.
- **platform:** interfaces locales, caché de vecinos y estado Wi-Fi mediante herramientas/API del sistema.
- **scanner:** modelo de alcance autorizado; no realiza sondeos.
- **wifi:** modelo de metadatos inalámbricos.
- **identification:** pistas de fabricante respaldadas por evidencia.
- **storage:** historial SQLite local.
- **cli:** comandos de diagnóstico, historial y exportación.
- **desktop:** panel gráfico inicial basado en egui/eframe.

### Reglas
1. Core no depende de crates de plataforma.
2. Los adaptadores solo leen metadatos locales y cachés del sistema.
3. La lectura de vecinos nunca envía paquetes ni sondea equipos.
4. Los recolectores informan campos ausentes como desconocidos.
5. Las identificaciones incluyen evidencia y confianza.
6. El historial permanece local y se exporta solo por petición explícita.

## English
NetVision separates platform-specific collection from domain logic. Core remains portable and performs no network operations.

### Modules
- **core:** shared types and validation.
- **platform:** local interfaces, neighbor cache, and Wi-Fi status through OS APIs/utilities.
- **scanner:** authorized-scope model; it does not probe hosts.
- **wifi:** wireless metadata model.
- **identification:** evidence-backed vendor hints.
- **storage:** local SQLite history.
- **cli:** diagnostics, history, and export commands.
- **desktop:** initial egui/eframe dashboard.

### Rules
1. Core must not depend on platform crates.
2. Adapters only read local metadata and OS caches.
3. Neighbor-cache reading never sends packets or probes devices.
4. Collectors report missing fields as unknown.
5. Identifications include evidence and confidence.
6. History remains local and is exported only on explicit request.
