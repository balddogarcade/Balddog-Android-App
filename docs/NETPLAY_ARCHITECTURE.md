# Arquitectura Netplay P2P y Resolución de Red (bald.dog ARCADE)

Este documento detalla la arquitectura de red multijugador peer-to-peer (P2P), el ciclo de vida de sincronización de rollback (GGRS), la resolución dinámica de candidatos ante limitaciones de NAT Hairpinning en routers hogareños y los protocolos de diagnóstico para la resolución de incidentes.

---

## 1. Visión General de la Topología

bald.dog ARCADE utiliza una topología **P2P híbrida con señalización centralizada y fallback automático a Cloudflare TURN**:
- **Señalización (Lobby y Emparejamiento):** Supabase (PostgreSQL + Realtime WebSockets) gestiona la creación de salas, estado de preparación (`is_ready`) e intercambio de candidatos de red (`slots_json`, incluyendo `relay_endpoint` y `voice_relay_endpoint` vía migración `054`).
- **Descubrimiento de IP Pública (STUN):** Servidor STUN estándar de Google (`stun.l.google.com:19302`) para resolver la dirección IP pública y puerto asignado por el router NAT de cada jugador.
- **Fallback TURN para Redes Móviles (CGNAT Simétrico):** Edge Function `turn-credentials` genera credenciales efímeras (`3600s` TTL) de **Cloudflare TURN** (`turn.cloudflare.com:3478` UDP). `HybridNetplaySocket` (y `VoiceSession`) intenta primero UDP P2P directo (0 ms extra en Wi-Fi/LAN) y conmuta `per-peer` a `ChannelData` tras **2.8s** iniciales sin respuesta o **>3.5s** de corte en partida (o auto-promoción simétrica).
- **Rollback Netplay (Entradas de Juego):** [GGRS](https://github.com/recallsingularity/ggrs) corriendo en el backend nativo en Rust (`rust/balddog-netplay`), enviando paquetes UDP directos o tunelizados transparentemente sin reiniciar la sesión.
- **Canal de Voz (Baja Latencia):** Audio full-duplex con códec Opus (`rust/balddog-android` y `Oboe`/AAudio) con el mismo patrón híbrido P2P + TURN.

```mermaid
flowchart TD
    subgraph Signaling["Fase 1: Señalización & STUN"]
        C1["Dispositivo P1"] <-->|STUN Request/Response| STUN["STUN (Google:19302)"]
        C2["Dispositivo P2"] <-->|STUN Request/Response| STUN
        C1 <-->|Publica candidato dual public/lan| SUPA[("Supabase: rooms.slots_json")]
        C2 <-->|Publica candidato dual public/lan| SUPA
    end

    subgraph Resolution["Fase 2: Resolución de Endpoints (NetplayEndpointResolver)"]
        DEC{"¿Misma IP pública WAN?"}
        C1 --> DEC
        C2 --> DEC
        DEC -->|SÍ: Misma Wi-Fi / NAT| LAN["Ruta Directa LAN (192.168.x.x)"]
        DEC -->|NO: Redes distintas| WAN["Ruta Pública WAN (STUN IP)"]
    end

    subgraph Match["Fase 3: Partida Activa P2P"]
        P1["P1 (GGRS Rust)"] <-->|UDP Directo: Inputs + Rollback| P2["P2 (GGRS Rust)"]
        P1 <-->|UDP Directo: Opus Audio Voice| P2
    end

    LAN --> Match
    WAN --> Match
```

---

## 2. El Problema del NAT Hairpinning (NAT Loopback)

### Causa Raíz
Cuando dos jugadores se encuentran físicamente en la misma red local (ej. ambos conectados a la misma Wi-Fi hogareña) y juegan en modo Online:
1. Ambos clientes resuelven la **misma dirección IP pública WAN** a través de STUN (ej. `186.156.23.107`).
2. Si los clientes envían paquetes UDP dirigidos a la IP pública externa del router:
   - Dispositivo 1 (`192.168.0.3`) envía paquete a `186.156.23.107:7132`.
   - El router recibe en su interfaz LAN un paquete con destino a su propia interfaz WAN.
3. La gran mayoría de routers comerciales residenciales **NO implementan NAT Hairpinning (NAT Loopback)**:
   - Descartan silenciosamente el paquete (drop).
   - O intentan enrutarlo hacia el ISP, donde es rechazado.

### Consecuencia en GGRS
- GGRS inicia siempre en `SessionState::Synchronizing`, intercambiando una ráfaga de paquetes UDP para acordar sincronización de reloj y cálculo de RTT.
- Sin NAT Hairpinning, **ningún paquete UDP llega al otro dispositivo**.
- GGRS permanece bloqueado indefinidamente en `SessionState::Synchronizing`.
- Como consecuencia, el ciclo de emulación Libretro (`core.take_video_frame()`) nunca ejecuta un solo fotograma de video, provocando que la pantalla quede completamente negra.

---

## 3. Solución Implementada: Candidatos Duales y Resolución ICE-like

Para resolver este problema sin obligar a los usuarios a activar configuraciones complejas en sus routers o cambiar manualmente a modo LAN, bald.dog ARCADE implementa una selección de candidatos estilo ICE:

### Formato de Candidato Dual
Al interactuar con STUN y la red local, cada dispositivo compone una cadena con ambos candidatos separados por un pipe (`|`):
```text
<public_stun_ip>:<public_port>|<local_lan_ip>:<local_port>
```
*Ejemplo:* `186.156.23.107:7059|192.168.0.3:7059`

Este formato se aplica tanto para el socket del juego (`endpoint`) como para el canal de voz (`voice_endpoint`).

### Algoritmo de Resolución (`NetplayEndpointResolver.kt`)
Al momento de lanzar la partida o medir ping entre pares:

```kotlin
fun resolveEffectiveEndpoint(peerEndpoint: String, myPublicIp: String?): String {
    val trimmed = peerEndpoint.trim()
    if (!trimmed.contains('|')) return trimmed // Compatibilidad con clientes legacy

    val parts = trimmed.split('|')
    val publicEp = parts[0].trim()
    val lanEp = parts.getOrNull(1)?.trim()

    val peerHost = publicEp.substringBefore(':').trim().removeSurrounding("[", "]")
    val myHost = myPublicIp?.substringBefore('|')?.substringBefore(':')?.trim()?.removeSurrounding("[", "]")

    // Si ambos comparten la IP pública WAN, conmutar a la IP LAN privada directa
    if (!myHost.isNullOrBlank() && peerHost == myHost && !lanEp.isNullOrBlank()) {
        return lanEp
    }
    // En caso contrario (redes distintas), usar el endpoint público STUN
    return publicEp
}
```

```mermaid
sequenceDiagram
    autonumber
    participant App1 as Celular 1 (192.168.0.3)
    participant Supa as Supabase Realtime
    participant App2 as Celular 2 (192.168.0.4)

    Note over App1, App2: Ambos en la misma Wi-Fi (IP Pública: 186.156.23.107)
    App1->>Supa: Anuncia slot 0: "186.156.23.107:7059|192.168.0.3:7059"
    App2->>Supa: Anuncia slot 1: "186.156.23.107:7132|192.168.0.4:7132"
    
    Note over App1: Compara IP pública de App2 con la propia (186.156.23.107 == 186.156.23.107)
    Note over App1: Selecciona LAN candidate: 192.168.0.4:7132
    Note over App2: Compara IP pública de App1 con la propia (186.156.23.107 == 186.156.23.107)
    Note over App2: Selecciona LAN candidate: 192.168.0.3:7059

    App1->>App2: UDP directo (192.168.0.3 -> 192.168.0.4:7132) [GGRS Sync]
    App2->>App1: UDP directo (192.168.0.4 -> 192.168.0.3:7059) [GGRS Sync]
    Note over App1, App2: GGRS Synchronized! Simulación 60 FPS activa.
```

---

## 4. Ciclo de Vida de Sincronización GGRS y Renderizado

En `rust/balddog-core/src/session.rs`, el bucle de emulación multijugador sigue una máquina de estados estricta:

1. **`SessionState::Synchronizing`:**
   - Se procesan los eventos `GgrsEvent::Synchronizing { addr, total, count }`.
   - Se emite un log informativo cada 2 segundos con el progreso de sincronización.
   - **IMPORTANTE:** Durante esta fase **NO** se llama a `p2p.advance_frame()`, por lo que el core libretro no avanza fotogramas y la pantalla no debe desbloquearse prematuramente.
2. **`SessionState::Running`:**
   - Se recibe el evento `GgrsEvent::Synchronized { addr }`.
   - Se desbloquea el overlay de carga en la UI (`netplaySynchronized = true`).
   - El bucle llama a `p2p.advance_frame()` y luego a `core.take_video_frame()`, renderizando los primeros gráficos del juego.
3. **`GgrsEvent::NetworkInterrupted` / `NetworkResumed`:**
   - Manejo transparente de fluctuaciones temporales de red con temporizador de reconexión.
4. **`GgrsEvent::Disconnected`:**
   - Cierre limpio de la sesión informando el motivo del corte.

---

## 5. Guía de Diagnóstico y Depuración Rápida

Cuando se reporte un problema de conexión en salas multijugador ("pantalla en negro" o "tiempo de espera agotado"):

### Paso 1: Consultar los Endpoints en Supabase
Ejecutar la consulta contra `public.rooms` para inspeccionar los slots y endpoints anunciados:
```bash
python3 -c "
import urllib.request, json, re
props = dict(re.findall(r'^([^#=]+)=(.*)$', open('local.properties').read(), re.M))
req = urllib.request.Request(
    f'https://api.supabase.com/v1/projects/{props[\"SUPABASE_PROJECT_ID\"]}/database/query',
    data=json.dumps({'query': 'SELECT id, status, mode, slots_json FROM public.rooms ORDER BY created_at DESC LIMIT 1;'}).encode('utf-8'),
    headers={'Authorization': f'Bearer {props[\"SUPABASE_ACCESS_TOKEN\"]}', 'Content-Type': 'application/json'}
)
with urllib.request.urlopen(req) as resp:
    print(json.dumps(json.loads(resp.read().decode('utf-8')), indent=2))
"
```
**Qué verificar:**
- Que cada slot tenga un endpoint con candidato dual: `"endpoint": "<wan_ip>:<port>|<lan_ip>:<port>"`.
- Si falta el separador `|`, uno de los dispositivos está ejecutando un APK desactualizado.

### Paso 2: Inspeccionar Logs de GGRS en Android (`adb logcat`)
Con el celular conectado por USB:
```bash
adb logcat -d | grep -E "GGRS|startNetplayGame|onLaunchNetplayMatch|BaldDogNetplay"
```
**Líneas esperadas en una sesión saludable:**
```text
I BaldDogNetplay: onLaunchNetplayMatch: room=..., peerAddrs=[192.168.0.4:7132], localPort=7059
I balddog: GGRS Synchronizing 192.168.0.4:7132: 1/10
I balddog: GGRS Synchronizing 192.168.0.4:7132: 10/10
I balddog: GGRS Synchronized con par 192.168.0.4:7132! Partida iniciando simulación
I balddog: Primer frame de emulación renderizado: 384x224
```

### Paso 3: Matriz de Pruebas Recomendadas
- **Prueba 1 (Misma Wi-Fi):** Ambos celulares en la misma red local. Verifica que el resolver seleccione automáticamente los candidatos LAN (`192.168.x.x`).
- **Prueba 2 (Redes Cruzadas):** Un celular en Wi-Fi y otro en Datos Móviles (4G/5G). Verifica que el resolver seleccione los endpoints públicos STUN (WAN).

---

## Emparejamiento Rápido, Relleno de Salas, Baneos y Links Mágicos (`048`)

1. **Cola atómica y relleno (`find_or_enqueue_match`):**
   - Prioriza el relleno (*backfill*) de salas públicas en `waiting` con actividad reciente (`< 2 min`), excluyendo salas donde el usuario esté en `banned_user_ids` y ordenando por `player_count DESC, created_at ASC` con `FOR UPDATE SKIP LOCKED`.
   - Si no hay sala disponible, empareja al usuario con otro jugador activo en `public.matchmaking_queue` (`< 90 s` desde el último heartbeat) o realiza upsert de 1 búsqueda activa por `user_id`.
2. **Promoción automática de anfitrión y cierre de salas vacías (`update_room_slot`):**
   - Al salir el anfitrión (`leave`) en `waiting`, promueve al siguiente jugador sentado como `host_id` y `ready = true`. Si la sala queda con 0 jugadores, pasa automáticamente a `closed`.
3. **Baneo por sala (`ban_room_player`):**
   - Solo el anfitrión puede banear jugadores en `waiting`, eliminando su slot, borrando sus `room_messages` en esa sala y bloqueando su reingreso mediante `banned_user_ids`.
4. **Métricas en vivo (`get_matchmaking_stats`) y Links Mágicos (`get_public_open_rooms`):**
   - `MainShellScreen` consulta `get_matchmaking_stats()` cada 12s en la pestaña Salas.
   - `AndroidManifest.xml` y `MainActivity` soportan Android App Links (`https://bald.dog/room/<uuid>` y `balddog://room/<uuid>`) validados con `MatchmakingPolicy`.
   - `RoomLobbyScreen` descarga automáticamente la ROM en segundo plano mostrando una barra de avance en el botón **"MARCAR LISTO"**.

---

## Arquitectura Híbrida P2P + Cloudflare TURN (Definiciones de Diseño)

Para eliminar los timeouts de `SessionState::Synchronizing` en redes móviles (4G/5G detrás de CGNAT simétrico) sin afectar la latencia ni el flujo P2P directo en Wi-Fi/LAN, la arquitectura sigue estas **30+10 definiciones de diseño**:

### Transporte y Conmutación (`rust/balddog-netplay`)
1. **Umbral de Fallback Inicial:** `2.8s` sin respuesta P2P directa antes de conmutar a Cloudflare TURN.
2. **Failover Continuo (Mid-Game):** Si durante una partida activa se corta la ruta directa por `> 3.5s` (ej. cambio Wi-Fi → 4G en caliente), conmutar automáticamente a TURN antes de vencer `disconnect_timeout`.
3. **Granularidad `per-peer`:** En salas de 2–4 jugadores, la ruta se decide por cada par independientemente.
4. **Recepción Dual + Auto-promoción Simétrica:** Escucha simultánea en socket directo y `TurnClient`; si llega un paquete válido de un par por `TURN` mientras `Direct` no responde, conmuta de inmediato a `TurnRelay`.
5. **Traducción Transparente de Identidad en GGRS:** GGRS siempre ve el `peer.addr` lógico original; `HybridNetplaySocket` traduce internamente `peer.addr ↔ (direct_addr, relay_addr, channel_number)` sin reiniciar GGRS.
6. **Pre-binding desde `t = 0`:** Enviar `CreatePermission` + `ChannelBind` en background desde el segundo 0 para conmutar instantáneamente al llegar a `2.8s` / `3.5s`.
7. **Destino TURN en 4G ↔ Wi-Fi:** Usar `peer.relay_endpoint ?: peer.public_endpoint` como destino del `ChannelBind`.
8. **Permisos Estrictos:** `CreatePermission` y `ChannelBind` únicamente para los pares de la sala; descartar `ChannelData` de canales desconocidos.
9. **Compatibilidad RFC 5766 (`Data Indication`):** Decodificar también `Data Indication` (`0x0017`) para pares autorizados además de `ChannelData` (`0x4000..=0x7FFF`).
10. **Buffers y MTU:** Buffers de `2048` bytes en `TurnClient` sin fragmentación propia, manteniendo la fragmentación estándar de GGRS.
11. **Continuidad del Socket TURN:** Socket UDP dedicado en Rust (`balddog-android`) reutilizable desde el Lobby hasta `GameActivity` preservando la 5-tupla NAT, sin colisionar con `LobbyLatencyMonitor` ni con el socket P2P de GGRS.
12. **Resiliencia del `Allocate` Inicial:** Hasta 3 intentos UDP (`~1.2s` c/u) en background antes de degradar a P2P directo.
13. **Partidas Largas (`> 5 min`) y `438 Stale Nonce`:** Renovación automática no-bloqueante de `Allocation` + `Permission` + `ChannelBind` cada `~240s`, manejando `438 Stale Nonce` sin cortar `ChannelData`.
14. **Ciclo Android (Minimizar/Reanudar):** Failover continuo + re-`Allocate` automático si el socket TURN reporta error de red al reanudar.
15. **I/O 100% No-bloqueante en `balddog-emu`:** Cero `sleep` o llamadas bloqueantes dentro del bucle de 60 FPS; todo `fetch` HTTP y `Allocate` inicial corre en `Dispatchers.IO`.
16. **Resolución DNS IPv4-first:** Resolver `turn.cloudflare.com:3478` priorizando IPv4 (`0.0.0.0:0`) con fallback a IPv6.
17. **Transporte TURN y Crates:** UDP puro (`:3478`) con crates RustCrypto (`hmac`, `sha1`, `md-5`, MIT/Apache-2.0) verificados con `cargo-deny`.
18. **Alcance (Juego + Voz):** Cubre tanto **GGRS** como el **canal de voz Opus**.
19. **Limpieza Explícita (`Refresh(0)`):** Enviar `Refresh(lifetime = 0)` *best-effort* y cerrar sockets TURN al salir del lobby (sin partida) o en `stop_game()`.
20. **Timers GGRS Sin Cambios:** Mantener `input_delay = 2` (online), `disconnect_timeout_secs = 20`, `DISCONNECT_NOTIFY_DELAY_SECS = 3`, y timeout de sincronización total de `25s` en `GameActivity`.

### Backend, Lobby, UX, Seguridad y Calidad
21. **Momento de `Allocate` y Aislamiento entre Salas:** En background al entrar al Lobby Online (`mode != "lan"`). Al reclamar slot en una sala nueva, `relay_endpoint` arranca en `null`; `leave` limpia el slot completo.
22. **Atomicidad SQL `054` (`COALESCE`):** `update_room_slot` actualiza `relay_endpoint` / `voice_relay_endpoint` de forma aditiva sin sobrescribir `endpoint` STUN ni resetear `is_ready`.
23. **Re-alocación en Revanchas:** Al volver al `RoomLobbyScreen` tras `stop_game()`, re-alocar usando credenciales cacheadas en `TurnCredentialsManager`.
24. **Tolerancia a Fallos:** Degradación elegante a P2P directo; nunca bloquear el lobby, el botón **LISTO** ni el lanzamiento.
25. **Salas LAN (`mode == "lan"`):** Omitir por completo toda lógica, llamadas HTTP y sockets TURN.
26. **TTL y Caché:** TTL de `3600s` con caché en memoria y renovación automática si faltan `< 600s`.
27. **Seguridad Edge Function `turn-credentials`:** Validar JWT (`is_anonymous === false`), membresía en `room_id` activa (si se envía) y cooldown en memoria por `uid` de `15s` (sin tabla extra en PostgreSQL).
28. **UX en Lobby y Partida:** Badge **`RELAY`** en la tarjeta del jugador en el lobby si no hay ping directo pero sí `relay_endpoint`; en partida, transición en overlay (*"CONECTANDO P2P DIRECTO..."* → *"RED MÓVIL DETECTADA — CONECTANDO VÍA CLOUDFLARE TURN..."*) y badge discreto **`RELAY`** junto al ping en el HUD solo cuando `using_turn_relay == true`.
29. **Telemetría PII-free y Versionado:** Crashlytics, Analytics y Performance registran únicamente `transport_route`, tiempos y códigos numéricos (cero IPs o secretos). Cambios registrados bajo `## [Unreleased]` en `CHANGELOG.md` sin tags.
30. **Trazabilidad:** Commits periódicos en inglés, autor exclusivo `cjbaezilla`, cero secretos expuestos.
