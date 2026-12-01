# bald.dog ARCADE (Android)

[![Android](https://img.shields.io/badge/Android-arm64--v8a%20%7C%20minSdk%2026-3DDC84?logo=android&logoColor=white)](https://github.com/balddogarcade/Balddog-Android-App/releases)
[![Rust + Kotlin](https://img.shields.io/badge/Engine-Rust%20%2B%20Kotlin-orange?logo=rust&logoColor=white)](#características-técnicas-y-arquitectura)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](#licencia)
[![Web](https://img.shields.io/badge/Web-bald.dog-7C3AED)](https://bald.dog)

![bald.dog ARCADE](resources/images/cover.webp)

Cliente nativo de **bald.dog ARCADE** para Android (`arm64-v8a`). Combina una interfaz moderna en **Kotlin + Jetpack Compose** con un motor de emulación y *netplay* con *rollback* escrito en **Rust** (`wgpu`, `oboe`, `ggrs`) sobre **FinalBurn Neo (libretro)**, respaldado por **Supabase** e **IPFS** para el catálogo de juegos, salas multijugador y descargas verificadas de ROMs.

> **Cero Pay-to-Win (P2W): Solo Habilidad y Pasión**
> En **bald.dog ARCADE** no existen ventajas de pago, potenciadores comprables, vidas extra ni atajos. Todos los jugadores compiten bajo exactamente las mismas reglas clásicas de los salones arcade: aquí solo cuentan tus reflejos, tu conocimiento del juego, tu habilidad y tu pasión.

![Cero Pay-to-Win](resources/images/nop2w_cover.webp)

---

## ¿Qué es 1CC? y Ranking Mundial

![1CC y Ranking Mundial](resources/images/1cc_cover.webp)

En la cultura arcade, **1CC** significa ***One Credit Clear*** (o *One Coin Clear*): la hazaña de completar un juego —o alcanzar la mayor puntuación posible— utilizando **una sola moneda (un único crédito)**, sin recurrir jamás a un *continue*.

### Cómo funciona la mecánica 1CC en bald.dog ARCADE
- **Control estricto desde el frame 0:** El motor supervisa la memoria del juego en tiempo real mediante **rcheevos** (`RETRO_MEMORY_SYSTEM_RAM`) desde el instante en que arranca la placa (boot, pantalla de título, selección de personaje y partida activa).
- **Una moneda, una oportunidad:** Si en cualquier momento de la sesión se insertan 2 o más créditos o se utiliza un *continue*, la elegibilidad 1CC se descalifica de inmediato y el puntaje queda congelado de forma permanente para ese intento.
- **Indicador en vivo:** Dentro de la partida puedes consultar en todo momento tu puntaje actual y si tu sesión sigue siendo válida para 1CC desde el menú rápido (`InGameQuickMenu`).
- **Ranking Mundial Top 50:** Cada título cuenta con su propia tabla de clasificación mundial (Top 50) y hoja de rango personal. Si juegas sin conexión, la cola local (`PendingScoreQueue`) resguarda tus récords válidos para enviarlos en cuanto recuperes conectividad.

---

## Sistema Anti-Cheat y Replays Verificados

![Anti-Cheat y Replays Verificados](resources/images/anticheat_cover.webp)

Para que cada posición en el Ranking Mundial sea 100 % legítima, ninguna puntuación se acepta por simple palabra del cliente:

- **Grabación determinista frame a frame:** Durante toda sesión válida de 1CC, el emulador registra automáticamente cada entrada de control en formato Libretro `BSV1` comprimido con **Zstandard** (`.bsv.zst`, manteniendo compatibilidad retroactiva con `.bsv.gz`) y lo sube a Supabase Storage.
- **Verificación automática en servidor (*headless*):** Un trabajador automático en GitHub Actions (`.github/workflows/verify-replays.yml` con `verify_replay.rs` y `scripts/verify-replays-worker.py`) descarga la ROM verificada, ejecuta la partida desde cero en una compilación determinista de `fbneo_libretro.so` para Linux y comprueba criptográficamente los hashes (`SHA-256` / `CRC32`), la ausencia de créditos extra y que el puntaje final coincida exactamente con el reportado (ver [docs/REPLAY_VERIFICATION.md](docs/REPLAY_VERIFICATION.md)).
- **Transparencia total para la comunidad:** Cualquier jugador puede reproducir los replays del Top 50 directamente desde `GameLeaderboardSheet` con controles de velocidad `1x / 2x / 4x`, pausa, reinicio y barra de progreso (`ReplayHudOverlay`).
- **Exportación local:** También puedes guardar capturas en PNG (`Pictures/balddog ARCADE/`) y clips de video en H.264 MP4 (`Movies/balddog ARCADE/`) mediante `MediaCodec` + `MediaMuxer` + `MediaStore`.

---

## Modo Multijugador: Hasta 4 Jugadores en Wi-Fi y Redes Móviles

![Multijugador hasta 4 jugadores](resources/images/multijugador_cover.webp)

Revive la experiencia cooperativa y competitiva de las recreativas con **hasta 4 jugadores simultáneos** en tiempo real, tanto en la misma red local como a distancia.

### Tecnología diseñada para Wi-Fi y Redes Móviles (4G/5G)
- **Rollback Netplay con GGRS:** Nuestro motor en Rust (`balddog-netplay`) implementa *rollback netplay* mediante **GGRS**, lo que permite que tus controles respondan al instante sin esperar la confirmación de cada frame por la red, absorbiendo variaciones de latencia (*jitter*) propias de las conexiones móviles.
- **Resolución inteligente de red (Candidatos Duales `WAN|LAN`):** Cada jugador anuncia un candidato dual que combina su endpoint público y su IP local. Si dos o más jugadores están en el mismo Wi-Fi, el sistema evita el bloqueo por *NAT Hairpinning* de los routers domésticos y enruta el tráfico directamente por LAN.
- **Soporte para redes móviles restrictivas (STUN + Cloudflare TURN):** Cuando juegas con datos móviles (CGNAT), la app combina *NAT traversal* vía **STUN** con una arquitectura híbrida respaldada por **Cloudflare TURN** para garantizar la conectividad entre pares incluso detrás de redes celulares estrictas.
- **Salas en tiempo real y acceso instantáneo:**
  - Descubrimiento automático en red local mediante Android NSD (`LanNsdManager`).
  - Lobbies en tiempo real, gestión de *slots* y chat de sala con **Supabase Realtime**.
  - Emparejamiento rápido (*Quick Matchmaking*) con relleno automático de salas en espera y enlaces mágicos / códigos QR (`https://bald.dog/room/<room_id>`).
- **Chat de voz P2P integrado:** Comunicación de voz de baja latencia con compresión **Opus**, *jitter buffer* adaptativo y detección de actividad de voz (VAD).

---

## Progresión y Rankings de Campeón 1CC

![Progresión y Rankings 1CC](resources/images/progresion_cover.webp)

Tu desempeño en los distintos juegos del catálogo construye tu reputación global dentro de la plataforma:

- **Puntos globales y Rangos Arcade (`ArcadeRank`):** Al completar partidas 1CC, escalar en las tablas de cada título y consagrarte campeón en diversos juegos, acumulas puntos globales que te hacen ascender por los niveles de rango (desde **Novato** hasta **Leyenda**).
- **Medallas (*Badges*) y perfiles públicos:** Desbloquea medallas por tus logros, presume tu historial de partidas, estadísticas de tiempo jugado y replays verificados en tu perfil público.
- **Comunidad y seguidores:** Conecta con otros jugadores mediante la red de seguidores (`user_follows`) y sigue de cerca las marcas de los mejores especialistas de cada juego. Todo se gana jugando, sin atajos ni compras.

---

## Características Técnicas y Arquitectura

![Arquitectura Nativa Rust y Kotlin](resources/images/arquitectura_cover.webp)

- **Motor nativo en Rust (`balddog-core`)**:
  - Carga dinámica del core `libfbneo_libretro.so` mediante `libloading`.
  - Renderizado de video con `wgpu` conectado directamente a la superficie nativa de Android (`Surface` / `ANativeWindow` vía JNI).
  - Audio de baja latencia con `oboe` y *ring buffer* (`ringbuf`).
- **Imágenes IPFS en Edge (`IpfsImageUrlResolver` + `RemoteImageCache`)**: Portadas y galerías en formato WebP redimensionado vía `https://bald.dog/api/img` (caché global en Cloudflare Edge) con fallback automático a gateways IPFS y caché local LRU en memoria/disco.
- **Gestión de ROMs (`IpfsRomManager`)**:
  - Descargas desde IPFS con verificación estricta de integridad (`sha256` / `crc32`) según el catálogo definido en Supabase (las ROMs incluyen los archivos BIOS necesarios dentro de su `.zip`).
- **Controles adaptativos**:
  - Soporte para gamepads físicos (`ControllerManager`, `RetroJoypad`).
  - Controles táctiles personalizables en pantalla (`ArcadeTouchOverlay`, `TouchLayoutPrefs`).
- **Compatibilidad moderna de hardware (16 KB) y diagnóstico NDK:**
  - Binarios nativos en Rust compilados con alineamiento de páginas de memoria de **16 KB** (`-Wl,-z,max-page-size=16384`) para compatibilidad con los dispositivos Android más recientes, y separación de símbolos (`unstripped` / `stripped`) para **Firebase Crashlytics NDK**.
- **Autenticación, privacidad y control de datos**:

  ![Privacidad y Control Total](resources/images/seguridad_cover.webp)
  - Inicio de sesión con **Supabase Auth** mediante Google OAuth o correo verificado (únicamente cuentas registradas; el acceso de invitados o anónimo está prohibido).
  - Control total del usuario sobre sus datos, incluyendo la **eliminación completa de su cuenta y replays** directamente desde la aplicación.
  - Almacenamiento cifrado de sesión y caché (`EncryptedSharedPreferences` con recuperación vía Android Keystore), pool HTTP/2 compartido (`NetworkClientProvider`) y verificación de firma/anti-downgrade en actualizaciones OTA.
- **Seguridad y calidad en CI**:
  - Auditoría automatizada con **Gitleaks**, **cargo-audit**, **cargo-deny**, **Trivy**, **OpenSSF Scorecard** y **CodeQL** (`.github/workflows/security.yml`).
  - Control de calidad con **rustfmt**, **Clippy**, **Detekt**, **ktlint**, **JetBrains Qodana** y **SonarCloud** (`.github/workflows/quality.yml`). Ver [docs/CI_QUALITY_AND_SECURITY.md](docs/CI_QUALITY_AND_SECURITY.md).

---

## Catálogo Actual (30 Juegos Curados)

![Catálogo Curado e IPFS](resources/images/catalogo_cover.webp)

El catálogo inicial incluye **30 títulos clásicos verificados** con soporte para ROMs distribuidas por **IPFS**, portadas y metadatos enriquecidos, y sistemas arcade clásicos (**CPS-1, CPS-2, Neo Geo, Konami, Toaplan, Irem, Data East, Technos Japan, Sega System 16B/32, Midway, Banpresto y Atlus**):

| Título | Slug | Sistema | Jugadores máx. | Modo |
| :--- | :--- | :--- | :---: | :--- |
| Altered Beast | `altbeast` | Sega System 16B | 2 | Cooperativo |
| Battletoads Arcade | `btoads` | Arcade | 3 | Cooperativo |
| Cadillacs and Dinosaurs | `dino` | CPS1 | 3 | Cooperativo |
| Captain Commando | `captcomm` | CPS1 | 4 | Cooperativo |
| Double Dragon II: The Revenge | `ddragon2` | Technos Japan | 2 | Cooperativo |
| Dragon Ball Z 2: Super Battle | `dbz2` | Banpresto | 2 | Competitivo |
| Dungeons & Dragons: Tower of Doom | `ddtod` | CPS2 | 4 | Cooperativo |
| Final Fight | `ffight` | CPS1 | 2 | Cooperativo |
| Ghouls 'n Ghosts | `ghouls` | CPS1 | 2 | Cooperativo |
| Knights of the Round | `knights` | CPS1 | 3 | Cooperativo |
| Metal Slug 3 | `mslug3` | NEOGEO | 2 | Cooperativo |
| Metal Slug: Super Vehicle-001 | `mslug` | NEOGEO | 2 | Cooperativo |
| NBA Jam | `nbajam` | Midway | 4 | Cooperativo |
| Ninja Baseball Bat Man | `nbbatman` | Irem | 4 | Cooperativo |
| Power Instinct | `powerins` | Atlus | 2 | Competitivo |
| Puzzle Bobble / Bust-A-Move | `pbobble` | NEOGEO | 2 | Cooperativo |
| RoboCop | `robocop` | Data East | 2 | Cooperativo |
| Snow Bros. 2: With New Elves | `snowbro2` | Toaplan | 4 | Cooperativo |
| Snow Bros.: Nick & Tom | `snowbros` | Toaplan | 2 | Cooperativo |
| Spider-Man: The Videogame | `spidman` | Sega System 32 | 4 | Cooperativo |
| Sunset Riders | `ssriders` | Konami | 4 | Cooperativo |
| Teenage Mutant Ninja Turtles | `tmnt` | Konami | 4 | Cooperativo |
| The King of Dragons | `kod` | CPS1 | 3 | Cooperativo |
| The Punisher | `punisher` | CPS1 | 2 | Cooperativo |
| The Simpsons | `simpsons` | Konami | 4 | Cooperativo |
| TMNT: Turtles in Time | `tmnt2` | Konami | 4 | Cooperativo |
| Tumble Pop | `tumblep` | Data East | 2 | Cooperativo |
| Undercover Cops | `uccops` | Irem | 3 | Cooperativo |
| Violent Storm | `viostorm` | Konami | 3 | Cooperativo |
| WWF WrestleFest | `wwfwfestu` | Technos Japan | 4 | Cooperativo |

---

## Estructura del Proyecto

```text
.
├── app/                          # App Android (Kotlin + Jetpack Compose)
│   └── src/main/
│       ├── java/dog/bald/arcade/
│       │   ├── data/             # Repositorio, modelos, Supabase e IPFS ROM manager
│       │   ├── engine/           # Puente JNI/Surface hacia Rust
│       │   ├── input/            # Gamepads, RetroJoypad y preferencias táctiles
│       │   ├── net/              # Descubrimiento LAN (NSD) y resolución de endpoints
│       │   └── ui/               # Pantallas (Auth, MainShell, RoomLobby), ViewModels y tema
│       ├── java/uniffi/          # Bindings Kotlin generados por UniFFI
│       └── jniLibs/arm64-v8a/    # Binarios nativos (.so)
├── rust/                         # Workspace de Rust
│   ├── balddog-core/             # Core de emulación (libretro + wgpu + oboe + ggrs)
│   ├── balddog-netplay/          # Transporte LAN y rollback P2P (GGRS)
│   └── balddog-android/          # Puente UniFFI + JNI y generador uniffi-bindgen
├── scripts/                      # Scripts de toolchain y compilación
│   ├── setup-toolchain.sh        # Instala/configura JDK, Android SDK/NDK y cargo-ndk
│   ├── build-fbneo-android.sh    # Compila libfbneo_libretro.so (arm64-v8a)
│   ├── build-rust.sh             # Compila libbalddog_android.so y genera bindings UniFFI
│   └── build-release.sh          # Compila APK y AAB de release
└── supabase/migrations/          # Esquema SQL, RLS, Realtime y catálogo inicial
```

---

## Requisitos

- **Sistema operativo**: Linux (para el toolchain y los scripts de compilación nativa).
- **Android**:
  - `minSdk`: 26 (Android 8.0)
  - `compileSdk`: 37.2 / `targetSdk`: 36
  - Arquitectura soportada: `arm64-v8a`
  - Android NDK `27.2.12479018`
  - JDK 17 o 21
- **Rust**: `rustup`, `cargo`, target `aarch64-linux-android` y `cargo-ndk`.
- **Herramientas base**: `git`, `curl`, `unzip`, `make`.

---

## Configuración Inicial

### 1. Instalar el toolchain

El script `scripts/setup-toolchain.sh` verifica o descarga JDK 21, Android Command Line Tools, Platform 36, Build-Tools 36, NDK `27.2.12479018`, agrega el target de Rust `aarch64-linux-android`, instala `cargo-ndk` y genera `scripts/env.sh`:

```bash
./scripts/setup-toolchain.sh
source scripts/env.sh
```

### 2. Configurar variables de Supabase y firma

Agrega las propiedades requeridas en `local.properties` (en la raíz del proyecto) o expórtalas como variables de entorno:

```properties
# Ruta al Android SDK (normalmente generada por Android Studio / Gradle)
sdk.dir=/ruta/a/Android/Sdk

# Configuración de Supabase (requerida para BuildConfig)
SUPABASE_URL=https://tu-proyecto.supabase.co
SUPABASE_ANON_KEY=tu-anon-key

# Opcional: administración y migraciones de Supabase (nunca se empaqueta en el APK)
SUPABASE_PROJECT_ID=tu-project-ref
SUPABASE_DB_PASSWORD=tu-db-password
SUPABASE_ACCESS_TOKEN=sbp_tu_personal_access_token

# Opcional: firma para compilaciones release (APK / AAB)
BALDDOG_KEYSTORE_PATH=/ruta/al/keystore.jks
BALDDOG_KEYSTORE_PASSWORD=tu_password
BALDDOG_KEY_ALIAS=tu_alias
BALDDOG_KEY_PASSWORD=tu_key_password
```

### 3. Base de datos Supabase

Aplica las migraciones ubicadas en `supabase/migrations/` a tu proyecto de Supabase:

1. `supabase/migrations/001_initial_schema.sql` — Crea las tablas `profiles`, `game_bios`, `games`, `rooms` y `room_messages`, triggers, políticas RLS y Realtime.
2. `supabase/migrations/002_seed_curated_games.sql` — Inserta el catálogo inicial de juegos curados.
3. `supabase/migrations/003_private_rooms.sql` — Agrega `rooms.is_private` e `idx_rooms_status_private` para salas privadas.
4. `supabase/migrations/004_game_stats.sql` — Agrega contadores de descargas/tiempo jugado, `user_game_stats` y RPCs atómicas (`increment_game_download`, `record_play_session`).
5. `supabase/migrations/005_leaderboards_schema.sql` — Tabla de récords con `UNIQUE(game_id, user_id)` y RLS estricto para clientes.
6. `supabase/migrations/006_leaderboard_rpcs.sql` — RPCs atómicas (`submit_high_score`, `get_game_leaderboard`, `get_my_game_rank`).
7. `supabase/migrations/007_seed_score_configs.sql` — Semilla inicial de `score_config` con `max_valid_score` verificado.
8. `supabase/migrations/008_profile_rpcs.sql`..`014_seed_mslug3_viostorm_score_configs.sql` — Expresiones empíricas de RAM para 22 juegos verificados (CPS-1, CPS-2, Neo Geo, Toaplan, Konami, Irem, Data East, Technos, etc.).
9. `supabase/migrations/015_replays_storage_and_schema.sql` — Bucket `replays` en Storage, columnas `high_scores.replay_path` y RPCs actualizadas de leaderboards.
10. `supabase/migrations/016_match_history_and_profile_replays.sql` — Historial de partidas, seguimiento de sesiones y replays de perfil.
11. `supabase/migrations/017_replay_verification.sql` — Esquema y RPCs de verificación headless de replays.
12. `supabase/migrations/018_fix_max_valid_score.sql` — Ajustes en la validación de puntajes.
13. `supabase/migrations/019_public_profiles_and_social.sql` — Sistema de perfiles públicos, enlaces sociales y restricciones de usuarios registrados.
14. `supabase/migrations/020_user_follows.sql` — Esquema y RPCs de red de seguidores (con Realtime habilitado en `055_realtime_user_follows.sql`).
15. `supabase/migrations/021_rankings_and_gamification_rpcs.sql` — Rankings globales, puntos y RPCs de gamificación.
16. `supabase/migrations/022_security_and_consistency_fixes.sql` — Endurecimiento consolidado de RLS, privilegios `SECURITY DEFINER` y correcciones anti-cheat.
17. `supabase/migrations/023_harden_replay_sha256_and_room_messages_rls.sql` — Unicidad de `SHA-256` en replays y endurecimiento RLS de `room_messages`.
18. `supabase/migrations/024_*`..`064_supporter_prepaid_months.sql` — Ajustes de `score_config` (`uccops`, `dino`, `simpsons`, `mslug3`, `snowbros`), Google OAuth y verificación de correo, RPCs públicas de estadísticas/perfiles/replays, metadatos de Arcade Database y portadas IPFS, limpieza automática de salas con `pg_cron`, endurecimiento de seguridad/privacidad y esquema/RPCs de membresía **Supporter (`👑`)** con Flow Chile (`062`–`064`).

---

## Documentación Técnica

- **[Agregar nuevos juegos a bald.dog ARCADE](docs/ADDING_GAMES.md)**: Guía paso a paso sobre obtención de ROMs, distribución en Pinata/IPFS, ingeniería inversa de memoria con `ram_probe`, calibración de expresiones `rcheevos` y validación en Android.
- **[Arquitectura Netplay](docs/NETPLAY_ARCHITECTURE.md)**: Topología P2P, ciclo de vida de GGRS, resolución dual `WAN|LAN`, arquitectura híbrida con Cloudflare TURN y diagnóstico de NAT hairpinning.
- **[Sistema de Gamificación y Rankings](docs/GAMIFICATION.md)**: Guía completa de puntos globales, niveles `ArcadeRank`, medallas y reglas de desempate.
- **[Replays, Historial y Anti-Cheat](docs/REPLAYS_AND_HISTORY.md)**: Especificaciones de grabación determinista `BSV1`, verificación headless en servidor e historial de partidas.
- **[Crashlytics y Diagnóstico](docs/CRASHLYTICS_AND_DIAGNOSTICS.md)** / **[Seguridad y Firma](docs/SECURITY_AND_SIGNING.md)** / **[Calidad y Seguridad en CI](docs/CI_QUALITY_AND_SECURITY.md)** / **[Auditoría de Leaderboards](docs/ROM_LEADERBOARD_AUDIT.md)**.
- **[Manual de Marca](docs/BRAND_MANUAL.md)**: Lineamientos de diseño, paleta de colores, tipografía y uso del logotipo.
- **[Correos Transaccionales y DNS en Cloudflare](docs/EMAIL_AND_CLOUDFLARE.md)**: Configuración de Resend (`noreply@bald.dog`), registros DNS en Cloudflare (DKIM/SPF/DMARC) y flujo idempotente de correo de bienvenida.
- **[Referencia de API Arcade Database](docs/ARCADE_DATABASE_API_REFERENCE.md)**: Endpoints y esquema de 34 campos para enriquecer `public.games` mediante `scripts/enrich-games-metadata.py` (con respaldo de imágenes en Pinata/IPFS).
- **[Google Analytics para Firebase (GA4)](docs/ANALYTICS.md)**: Instrumentación de eventos sin PII (`AnalyticsHelper`) y verificación en tiempo real con Firebase DebugView.
- **[Firebase Performance Monitoring](docs/PERFORMANCE.md)**: Trazas personalizadas (`PerformanceHelper`) para arranque de ROMs y cuellos de botella en sincronización P2P.
- **[Pagos y Membresía Supporter (Flow Chile)](docs/FLOW_PAYMENTS.md)**: Arquitectura backend-signed `HMAC-SHA256`, abonos mensuales acumulables (`POST /payment/create`), migraciones `062`–`064` y cumplimiento normativo en Chile.

---

## Compilación

### 1. Compilar el core FinalBurn Neo (`libfbneo_libretro.so`)

Clona FBNeo en `.cache/FBNeo` en el commit fijado y compila el core determinista para `arm64-v8a`:

```bash
./scripts/build-fbneo-android.sh
```

### 2. Compilar el motor Rust y generar bindings de Kotlin

Para una compilación `debug` (por defecto) o `release`:

```bash
./scripts/build-rust.sh debug
# o para release:
./scripts/build-rust.sh release
```

Este paso genera `app/src/main/jniLibs/arm64-v8a/libbalddog_android.so`, copia `libc++_shared.so` y actualiza los bindings de UniFFI en `app/src/main/java/uniffi/balddog_android/`.

### 3. Compilar la aplicación Android

**APK Debug:**

```bash
./gradlew assembleDebug
```

> **Nota:** `assembleDebug` / `installDebug` requieren que `app/google-services.json` incluya el cliente `dog.bald.arcade.debug`. Si tu `google-services.json` solo registra `dog.bald.arcade`, usa `./gradlew installRelease` o `./scripts/build-release.sh` (Gradle usa firma debug por defecto si no hay keystore de release configurado).

**Release (APK + AAB):**

```bash
./scripts/build-release.sh
```

Los artefactos generados se guardan en:
- `app/build/outputs/apk/release/`
- `app/build/outputs/bundle/release/`

---

## Lanzamientos, Integridad y Actualizaciones en la App

Los lanzamientos se automatizan mediante `.github/workflows/release.yml` con tags `v*.*.*`:
- **Integridad:** Cada lanzamiento publica `app-release.apk.sha256` junto con procedencia SLSA (`actions/attest-build-provenance`) y un enlace al reporte informativo de VirusTotal API v3.
- **Actualizador integrado:** La app Android consulta GitHub Releases desde **Perfil -> Versión y Actualizaciones**, descarga el APK con seguimiento de progreso, verifica localmente su suma `SHA-256` antes de instalar y lanza el instalador nativo de Android.
- **Guías:** Consulta [docs/RELEASES_AND_UPDATES.md](docs/RELEASES_AND_UPDATES.md) y [docs/SECURITY_AND_SIGNING.md](docs/SECURITY_AND_SIGNING.md).

---

## Infraestructura, Ecosistema Web y Mantenimiento

![Ecosistema Web y App bald.dog](resources/images/ecosistema_cover.webp)

- **Ecosistema Web + App (`bald.dog`):** Integración directa con la web pública [bald.dog](https://bald.dog) para compartir perfiles públicos, consultar estadísticas globales y unirse a salas multijugador mediante enlaces mágicos (`https://bald.dog/room/<room_id>`) o códigos QR.
- **Mantenimiento automático de base de datos (`pg_cron`):** Supabase ejecuta `public.cleanup_stale_rooms()` cada 5 minutos mediante `pg_cron` (`036_enable_pg_cron_maintenance.sql`) para cerrar salas huérfanas inactivas por más de 30 minutos.
- **Analítica dual:** Tanto la app Android como la web pública (`bald.dog`) comparten el mismo proyecto Firebase (`balddog`) para seguimiento unificado de eventos GA4 sin PII ([docs/ANALYTICS.md](docs/ANALYTICS.md)), complementado en la web por Cloudflare Web Analytics sin cookies.

---

## Licencia

Consulta los archivos del repositorio (el workspace de Rust está licenciado bajo `MIT`).
