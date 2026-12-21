# Project scope / Alcance del proyecto

## Español

### Misión
NetVision es una herramienta defensiva de visibilidad e inventario de redes. Busca facilitar la comprensión de la red local: interfaces activas, direcciones locales, dispositivos visibles mediante fuentes autorizadas y características Wi-Fi que el adaptador pueda informar.

### Usuarios previstos
- Personas que administran su propia red doméstica.
- Administradores y técnicos con autorización.
- Desarrolladores y estudiantes que aprenden redes en entornos locales seguros.

### Dentro del alcance
1. Mostrar interfaces de red y direcciones IP locales.
2. Mostrar gateway y rutas cuando el sistema operativo lo permita.
3. Inventariar dispositivos visibles en una red local autorizada.
4. Añadir hostname y MAC cuando estén disponibles mediante fuentes legítimas.
5. Mostrar SSID, banda, canal, señal y seguridad Wi-Fi cuando el adaptador/OS lo exponga.
6. Guardar historial local con control del usuario.
7. Explicar permisos faltantes y limitaciones del hardware.
8. Detectar presencia de dispositivos propios, incluida una PS4, mediante métodos documentados.

### Límites operativos
Solo se permite trabajar con redes y dispositivos propios o con permiso explícito. El comportamiento predeterminado será pasivo y de solo lectura. Cualquier descubrimiento activo futuro deberá ser opcional, explicado, limitado a un alcance declarado y cancelable. No se enviarán datos a servicios remotos por defecto.

### Fuera del alcance
NetVision no está diseñado para entrar en redes, eludir autenticación, interceptar comunicaciones privadas ni comprometer dispositivos. Consulta [NON_GOALS.md](NON_GOALS.md).

## English

### Mission
NetVision is a defensive network visibility and inventory tool. It aims to make local networks easier to understand: active interfaces, local addresses, devices visible through authorized sources, and Wi-Fi details exposed by the adapter.

### Intended users
- People managing their own home network.
- Administrators and technicians with authorization.
- Developers and students learning networking in safe local environments.

### In scope
1. Report network interfaces and local IP addresses.
2. Report gateways and routes when exposed by the operating system.
3. Inventory devices visible on an authorized local network.
4. Enrich records with hostnames and MAC addresses when legitimately available.
5. Display SSID, band, channel, signal, and Wi-Fi security when exposed by the adapter/OS.
6. Store local history under user control.
7. Explain missing permissions and hardware limitations.
8. Detect the presence of owned devices, including a PS4, through documented methods.

### Operating boundaries
Only networks and devices owned by the operator or covered by explicit permission may be assessed. Default behavior is passive and read-only. Any future active discovery must be opt-in, documented, restricted to a declared scope, and cancellable. No remote data transfer is enabled by default.

### Out of scope
NetVision is not designed to break into networks, bypass authentication, intercept private communications, or compromise devices. See [NON_GOALS.md](NON_GOALS.md).
