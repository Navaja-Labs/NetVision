# Non-goals — Funciones excluidas / Excluded functionality

## Español

NetVision es un proyecto defensivo de visibilidad e inventario. Las siguientes capacidades quedan expresamente fuera de su propósito y no se implementarán como funciones del producto.

### Sin hacking ni acceso no autorizado
NetVision no:
- Entrará en redes o dispositivos sin autorización.
- Adivinará, romperá, extraerá ni robará contraseñas, claves, tokens o credenciales.
- Evadirá inicios de sesión, controles de acceso, emparejamiento o autorización.
- Explotará vulnerabilidades ni automatizará compromisos de dispositivos.
- Incluirá payloads, cadenas de explotación, acceso shell ni ejecución remota arbitraria.
- Instalará malware, puertas traseras, agentes ocultos o mecanismos de persistencia.
- Ocultará actividad, evadirá monitoreo ni disfrazará el origen del tráfico.
- Realizará denegación de servicio, flooding, desautenticación Wi-Fi, interferencia o sabotaje.
- Interceptará comunicaciones privadas ni capturará su contenido.
- Robará sesiones, suplantará usuarios ni realizará phishing.
- Extraerá datos privados de dispositivos o cuentas.
- Escaneará rangos públicos o redes ajenas sin permiso.

### No es una suite ofensiva
NetVision no pretende convertirse en una suite de pentesting, framework de exploits, auditor de contraseñas, herramienta de interceptación de paquetes, weaponizer de vulnerabilidades ni herramienta de administración remota.

### Alternativas permitidas
- Información local y de solo lectura de interfaces y rutas.
- Inventario de dispositivos visibles mediante fuentes locales autorizadas.
- Metadatos Wi-Fi pasivos expuestos por el adaptador y el sistema operativo.
- Descubrimiento opcional, limitado y conservador en una LAN autorizada, si se justifica.
- Diagnóstico básico de conectividad sin eludir protecciones.
- Comprobación de presencia/estado mediante protocolos documentados y permisos legítimos.

### Aplicación
Toda función nueva debe revisarse contra este documento. Si requiere sigilo, ataques de credenciales, explotación, acceso no autorizado, interceptación privada o interrupción, debe rechazarse; no se añadirá como modo oculto ni como opción avanzada.

## English

NetVision is a defensive network visibility and inventory project. The following capabilities are explicitly outside its purpose and will not be implemented as product features.

### No hacking or unauthorized access
NetVision will not:
- Break into networks or devices without authorization.
- Guess, crack, dump, or steal passwords, keys, tokens, or credentials.
- Bypass login, access control, pairing, or authorization.
- Exploit vulnerabilities or automate device compromise.
- Provide payloads, exploit chains, shell access, or arbitrary remote command execution.
- Install malware, backdoors, covert agents, or persistence mechanisms.
- Hide activity, evade monitoring, or disguise traffic origin.
- Perform denial-of-service, flooding, Wi-Fi deauthentication, jamming, or sabotage.
- Intercept private communications or capture their contents.
- Steal sessions, impersonate users, or conduct phishing.
- Extract private data from devices or accounts.
- Scan public ranges or third-party networks without permission.

### Not an offensive security suite
NetVision is not intended to become a penetration-testing suite, exploit framework, password auditor, packet interception tool, vulnerability weaponizer, or remote administration tool.

### Permitted alternatives
- Read-only local interface and route information.
- Inventory of devices visible through authorized local sources.
- Passive Wi-Fi metadata exposed by the user's adapter and OS.
- Optional, limited, conservative discovery on an authorized LAN, if justified.
- Basic connectivity diagnostics that do not bypass protections.
- Presence/status checks through documented protocols and legitimate permissions.

### Enforcement
Every proposed feature must be reviewed against this document. Any feature requiring stealth, credential attacks, exploitation, unauthorized access, private interception, or disruption must be rejected rather than hidden behind an advanced setting.
