# Changelog

All notable changes to **bald.dog ARCADE** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.7.8] - 2026-12-15

### Fixed
- Fixed VirusTotal release report links returning 404 in `.github/workflows/release.yml` by using VirusTotal API v3 `GET /api/v3/files/upload_url` for APKs larger than 32 MB, validating HTTP `2xx` and `.data.id` responses before emitting `vt_url`, and omitting the URL from release notes if the scan is skipped or fails.

## [0.7.7] - 2026-12-15

### Fixed
- Fixed `darkseal` (*Dark Seal*) 1CC leaderboard `STA`/`SUB` conditions in `rust/balddog-core/src/retro/leaderboard.rs` and Supabase (`082_fix_darkseal_score_config.sql`), replacing `0x001B=1` (which is the selected character ID — `0` for Knight — causing Knight runs to remain at score `0`) with the real game state byte `0x0000=128` (`0x80` active gameplay for any character) for `STA` and `O:0xH0000=136_O:0xH0000=0_0xH0000=192` (`0x88` Continue/Game Over, `0x00` Title, `0xC0` Attract Demo) for `SUB`.

## [0.7.6] - 2026-12-14

### Fixed
- Fixed `mslug` (*Metal Slug: Super Vehicle-001*) 1CC leaderboard `STA`/`SUB` conditions in `rust/balddog-core/src/retro/leaderboard.rs` and Supabase (`081_fix_mslug_score_config.sql`), replacing the scene substate byte (`0x6F9D=8` / `0x6F9D!=8`, which dropped during `MISSION COMPLETE` / bonus tally and froze the UI score prematurely) with Neo Geo `BIOS_USER_MODE` (`0xFDAE=2`) + P1 active flag (`0x8155=1`) for `STA` and `0xFDAE!=2` for `SUB`.

## [0.7.5] - 2026-12-08

### Fixed
- Fixed `wof` (*Warriors of Fate*) 1CC leaderboard `STA`/`SUB` conditions in `rust/balddog-core/src/retro/leaderboard.rs` and Supabase (`080_fix_wof_score_config.sql`), replacing the unstable state byte (`0x654F`) with the deterministic P1 active flag (`0x7F8B=1` / `0x7F8B=0`) so mid-game transitions no longer freeze the UI score prematurely.

## [0.7.4] - 2026-12-08

### Fixed
- Fixed 1CC score tracking and replay submission failing in arcade games without a `START` button (such as *Teenage Mutant Ninja Turtles* / `tmnt` and other 4-player Konami titles) by activating `CoinTracker::player_started` when the leaderboard becomes active after at least one verified coin (`active && total_coins >= 1`) in `rust/balddog-core/src/session.rs`, covered by `coin_without_start_activates_tracking_when_leaderboard_becomes_active`.

## [0.7.3] - 2026-12-08

### Fixed
- Fixed `uccops` (`Undercover Cops`) 1CC leaderboard `STA` condition in `rust/balddog-core/src/retro/leaderboard.rs` and Supabase (`079_fix_uccops_score_config.sql`), replacing the unstable Video/Sprite RAM guard (`0x218DE=128`) with Work RAM active-game flag `0x14DDA=1` and valid lives/energy bounds (`0x14E3B<=10`, `0x1117E<=100`).

## [0.7.2] - 2026-12-08

### Fixed
- Fixed `pang` `rcheevos` leaderboard `VAL` expression and lifecycle test in `rust/balddog-core/src/retro/leaderboard.rs` by removing `A:b0xH023C*10000000_` (matching `079_fix_pang_score_config.sql`).
- Updated `score_config` `rcheevos` lifecycle tests in `rust/balddog-core/src/retro/leaderboard.rs` for `darkseal`, `nrallyx`, `prehisle`, and `slammast` (matching `077_fix_next_batch_score_configs.sql`).

## [0.7.1] - 2026-12-06

### Added
- Added 6 new 1CC-verified arcade games (`aburner2`, `darkseal`, `nrallyx`, `prehisle`, `slammast`, `wof`) with reverse-engineered `rcheevos` leaderboard expressions and lifecycle unit tests in `rust/balddog-core/src/retro/leaderboard.rs`.

## [0.7.0] - 2026-12-06

### Changed
- Upgraded Rust dependencies and migrated breaking APIs: `wgpu` `23.0.1` → `30.0.2` (`rust/balddog-core/src/video/renderer.rs`), `ggrs` `0.10.2` → `0.13.0` (`rust/balddog-netplay/src/lib.rs`), `hmac` `0.12.1` → `0.13.0` with `sha1`/`md-5` `0.11` (`rust/balddog-netplay/src/turn/protocol.rs`), `jni` `0.21.1` → `0.22.4`, and `zstd` `0.13.6` → `0.14.5`.
- Upgraded Android/Gradle dependencies: `gradle-wrapper` `9.9.2` → `9.9.3`, `kotlinx-serialization-json` `1.7.3` → `1.13.0`, `androidx.fragment:fragment-ktx` `1.8.5` → `1.9.1`, `net.java.dev.jna:jna` `5.15.0` → `5.19.1`, and `com.google.firebase.crashlytics` `3.0.2` → `3.0.8`.
- Upgraded GitHub Actions (`gitleaks-action` `v3`, `sonarqube-scan-action` `8.5.1`, `codeql-action` `4.39.5`, `trivy-action` `0.36.0`).
- Expanded `get_public_arcade_stats` `latest_replays` limit to 18 and moved Supabase DB scripts/docs to `Balddog-Database-Info`.

### Fixed
- Removed misnamed `autofix-ci/action` step in `.github/workflows/quality.yml` that failed all pull requests.
- Replaced `curl | python3` pipe in `.github/workflows/verify-replays.yml` to resolve OpenSSF Scorecard `PinnedDependencies` alert `#54`, and documented unmaintained transitive Rust advisories in `rust/deny.toml`.

## [0.6.11] - 2026-12-01

### Fixed
- Tightened **Tetris Plus** (`tetrisp`) 1CC leaderboard start condition (`071_fix_tetrisp_boot_ram_test.sql` and `rust/balddog-core/src/retro/leaderboard.rs`) to `STA:0xH0C11C>=2_0xH0C11C<=3` so the initial Mega System 32 POST/RAM test (`0x55` / `0x55555555` = `1,431,655,765`) no longer triggers a false active run on boot.

## [0.6.10] - 2026-12-01

### Fixed
- Fixed **Tetris Plus** (`tetrisp`) 1CC leaderboard state flag (`070_fix_tetrisp_state_flag.sql` and `rust/balddog-core/src/retro/leaderboard.rs`), replacing `0xH0CCD4` (which stayed `0` in Normal Mode and dropped to `0` mid-run in Puzzle Mode around 20,100 points) with `STA:0xH0C11C>0` and `SUB:0xH0C11C=0` (`0` in boot/attract/Game Over, `2` in Normal Mode, `3` in Puzzle Mode).

## [0.6.9] - 2026-12-01

### Fixed
- Reverted the `*2` multiplier in **Tetris Plus** (`tetrisp`) leaderboard expression (`069_revert_tetrisp_x2.sql` and `rust/balddog-core/src/retro/leaderboard.rs`) back to `VAL:0xX0CC98` so the web and Android HUDs do not double `1P SCORE` (e.g., showing `40,200` when `1P SCORE` is `20,100`).

## [0.6.8] - 2026-12-01

### Fixed
- Fixed **Tetris Plus** (`tetrisp`) 1CC leaderboard score expression (`068_fix_tetrisp_lboard_score.sql` and `rust/balddog-core/src/retro/leaderboard.rs`) by multiplying `0xX0CC98` by `2` (`VAL:0xX0CC98*2`), matching the actual `1P SCORE` displayed in-game instead of reporting half the score.

## [0.6.7] - 2026-12-01

### Changed
- Routed IPFS game cover and gallery image requests through the Cloudflare Edge Image Proxy (`https://bald.dog/api/img?...&f=webp`) via `IpfsImageUrlResolver` (`app/src/main/java/dog/bald/arcade/data/IpfsImageUrlResolver.kt`) with bucketed `widthHint` sizing (`640` in gallery cards, `1080` in lightbox) and automatic fallback to the direct HTTPS gateway URL inside `RemoteImageCache.load()` (`GameCoverImage.kt`, `GameDetailHeader.kt`, `GameDetailGallery.kt`), covered by `IpfsImageUrlResolverTest`.

## [0.6.6] - 2026-12-01

### Added
- Added 4 new arcade titles to the catalog (`065_add_pang_and_tetris_games.sql`): `pang` (*Pang (World)*), `atetris` (*Tetris (Atari)*), `tetrisp` (*Tetris Plus*) with verified 1CC `rcheevos` leaderboards (`rust/balddog-core/src/retro/leaderboard.rs`), and `tetrisp2` (*Tetris Plus 2*) in free-play mode without ranking, along with optimized WebP covers and IPFS ROM/artwork assets.
- Database schema and RPC migrations for Flow Chile Supporter membership (`062_flow_subscriptions.sql`, `063_get_supporter_usernames_rpc.sql`, and `064_supporter_prepaid_months.sql` adding `profiles.is_supporter`, `supporter_since`, `supporter_period_start`, `supporter_expires_at`, and `get_supporter_usernames`).
- Added `flow-payments` agent skill (`.agents/skills/flow-payments/SKILL.md`) and integration documentation (`docs/FLOW_PAYMENTS.md`).

## [0.6.5] - 2026-11-30

### Fixed
- Fixed `PreStartCoinProbe` (`rust/balddog-core/src/session.rs`) leaking `RETRO_COIN_MASK` into `.bsv.zst` recordings when holding the coin button for 6+ frames (`> COIN_PROBE_TOTAL_FRAMES`), which split a single press into two coin pulses and caused `verify_replay` to reject valid 1CC runs (e.g., Tumble Pop) with `multiple_credits_detected`.

## [0.6.4] - 2026-11-29

### Changed
- Reduced the navigation bar logo height in `MainShellScreen` from `34.dp` to `24.dp` while keeping startup and auth screen logo sizes unchanged.

## [0.6.3] - 2026-11-29

### Changed
- Updated `app/src/main/res/drawable-nodpi/logo_text.webp` with the new Neo Geo-inspired logo artwork used across the navigation bar (`MainShellScreen`), startup/preload screen (`AppPreloadScreen`), and authentication screen (`AuthScreen`).

## [0.6.2] - 2026-11-28

### Fixed
- Hardened `STA` conditions against post-Game Over attract-mode demo activations in `score_config.lboard` for `ddtod` (`0x8753=255`), `tmnt` (`0x00B6=1`), and `tmnt2` (`0x00B7=1`) in `rust/balddog-core/src/retro/leaderboard.rs` and Supabase (`060_harden_demo_and_selection_score_configs.sql`).
- Fixed zero-value `SUB` triggers and boot/attract-mode false activations in `score_config.lboard` for `mslug` (`0x6F9D`), `viostorm` (`0xDE8E`), `kod` (`0x8F22`), `dbz2` (`0x7892` + `0x000B`), and `uccops` (`0x218DE` guard) in `rust/balddog-core/src/retro/leaderboard.rs` and Supabase (`059_fix_zero_trigger_and_boot_score_configs.sql`).
- Fixed combat-flicker and attract-mode false activation issues in `score_config.lboard` for `altbeast` (`0x0C87`), `ghouls` (`0x06CF` + `0x02D4`), `ddragon2` (`0x0026`), `nbbatman` (`0x13595`), and `snowbros` (`0x0036` + `0x15A6`) in `rust/balddog-core/src/retro/leaderboard.rs` and Supabase (`058_fix_combat_flicker_score_configs.sql`), verified via automated FBNeo RAM lifecycle probing.
- Fixed RoboCop (`robocop`) 1CC leaderboard score desynchronization where `0x04A1` dropped to `0` mid-game and triggered `SUB` prematurely (freezing the tracked score while the HUD kept counting) and falsely activated during attract-mode demos; switched `score_config.lboard` to master game-state byte `0x5B39` (`STA:0xH5B39=5::CAN:0=1::SUB:0xH5B39!=5::VAL:A:b0x 3214*10000_M:b0x 3216`) in `rust/balddog-core/src/retro/leaderboard.rs` and Supabase (`057_fix_robocop_score_config.sql`).

## [0.6.1] - 2026-11-28

### Fixed
- Fixed `dlopen failed` when launching a ROM under `useLegacyPackaging = false`: added a fallback in `LibretroCore::load` (`rust/balddog-core/src/retro/core.rs`) to open `libfbneo_libretro.so` by library name when the unextracted `nativeLibraryDir` path is absent on disk, and updated `engine_info` (`rust/balddog-core/src/lib.rs`) to check both the filesystem path and `Library::new("libfbneo_libretro.so")`.

## [0.6.0] - 2026-11-28

### Added
- Added quick follow `"+"` buttons for non-followed players in `MatchPlayersDialog` (`ProfileComponents`), `RankingsScreen`, and `GameRankingScreen`, wired to `MainShellScreen`'s optimistic `followUserOptimistically` state.
- Added a follower removal button (`"X"`) in `FollowListScreen` when viewing one's own followers list, backed by `ArcadeRepository.removeFollower` and the new `remove_follower` Supabase RPC (`056_remove_follower_rpc.sql`) to delete entries from `public.user_follows` and refresh profile counters.
- Added a quick follow `"+"` badge on the top-right corner of other players' avatars in `RoomLobbyScreen` (`PlayerSlotCard`) when not already following them, plus a real-time `FollowerNotificationBanner` in the bottom-right corner of `MainShellScreen` (via `observeNewFollowers` and `055_realtime_user_follows.sql`) with queue/deduplication, follow-back `"+"` button, profile navigation, and automatic deferral while playing in `GameActivity`.
- Added a "Ver" button to each match history entry in `ProfileScreen` (`ProfileMatchHistoryRow`) that opens a `MatchPlayersDialog` listing the match participants (`playersJson`) so users can navigate directly to their public profiles (`PublicProfileScreen`).
- Hybrid P2P + Cloudflare TURN (RFC 5766 UDP) relay fallback for online netplay (`GGRS`) and Opus voice chat to eliminate `SessionState::Synchronizing` timeouts on symmetric CGNAT mobile networks (4G/5G) without affecting Wi-Fi/LAN latency.
- Added `turn-credentials` Supabase Edge Function (`3600s` TTL, registered-user JWT validation, optional `room_id` membership check, 15s cooldown) and additive `054_add_relay_endpoint_to_room_slots.sql` migration (`COALESCE` preservation in `update_room_slot`).
- Added RFC 5766 TURN protocol + non-blocking `TurnClient` (`240s` auto-renewal, `438 Stale Nonce` recovery, `Refresh(0)` cleanup, IPv4-first DNS), `HybridNetplaySocket` (`per-peer` `2.8s` initial fallback, `3.5s` mid-game failover, `t=0` pre-binding, symmetric auto-promotion), and `TurnCredentialsManager` with `RELAY` badges in `RoomLobbyScreen` and `GameActivity` HUD plus Firebase observability.

### Fixed
- Fixed `Security Audit` CI workflow (`cargo-deny`) failing on `RUSTSEC-2025-0141` (`bincode 1.3.3` marked as `unmaintained`) by ignoring that non-security advisory in `rust/deny.toml`, since `bincode 1.3.3` is required transitively by `ggrs` and `uniffi_macros`.
- Fixed 1CC ranking disqualification caused by pressing the `FICHA` button while a ROM is still booting/POSTing or via ultra-short taps: added counterfactual RAM verification (`CoinProbe` in `balddog-core`) that pulses `RETRO_COIN_MASK` for 3 frames plus 2 settle frames and compares `RETRO_MEMORY_SYSTEM_RAM` against a coinless re-simulation so ignored boot coins do not count against 1CC, fixed `ArcadePillButton` touch hit-area ordering in `ArcadeTouchOverlay` with haptic feedback and state-coupled labels (`VERIFICANDO...` / `FICHA · 1CC`), and added an in-game confirmation dialog in `GameActivity` before inserting a second credit in ranked 1CC sessions.
- Fixed quick-match Player 1 failing to enter the matched room and leaving the room to expire via `close_stale` while Player 2 waited inside: decoupled `enterMatchedRoom` from the cancellable `LaunchedEffect(isMatchmaking, currentUserId)` into `MainShellScreen`'s composition `scope` with an atomic `MatchmakingTransitionGate`, handled queue expiration when `fetchMyMatchmakingRow()` returns `null`, and extended the stale-host grace window from 12.5s to 20.5s in `RoomLobbyScreen` and 20s in `update_room_slot` (`053_harden_matchmaking_room_grace.sql`).
- Fixed QR/deep-link room joins (`https://bald.dog/room/<room_id>`) failing with `"The coroutine was canceled because it left the composition"` and leaving the user on the Catalog tab by launching the room lookup/join inside `MainShellScreen`'s composition `scope`, rethrowing `CancellationException`, reusing the preloaded `RoomDto` in `enterMatchedRoom`, and surfacing failures via `deepLinkErrorDialog`.

### Changed
- Unified all standalone HTTP clients (`ArcadeRepository`, `TurnCredentialsManager`, `IpfsRomManager`, `AppUpdateManager`, `RemoteImageCache`, `DiceBearPixelArt`) onto a shared `NetworkClientProvider` `OkHttpClient` connection pool and switched `TurnCredentialsManager` payloads to `kotlinx.serialization` `buildJsonObject`.
- Bounded `DiceBearPixelArt` memory/bitmap caches with `LruCache`, converted `RemoteImageCache` to bounded disk streaming with `inFlightLocks` cleanup, encrypted `ProfileCache` via `EncryptedSharedPreferences`, and added automatic startup cleanup of stale APKs in `cacheDir/updates/`.
- Eliminated 60 FPS CPU framebuffer copies (`LastFrameBuffer`) in `balddog-core` in favor of on-demand `LibretroCore::with_last_frame()` screenshot capture, and added direct JNI `NativeSurfaceBridge.setInputNative()` for low-overhead input delivery.
- Replaced 2-second REST room polling in `GameActivity` with `ArcadeRepository.observeRoomClosed()` via Supabase Realtime (`050_ensure_rooms_realtime_and_indexes.sql`) and deduplicated `setAudioDucking()` calls.
- Introduced `ArcadeRepository.getInstance()` singleton, `ProfileViewModel`, `MainShellViewModel`, and `RoomLobbyViewModel` (`lifecycle-viewmodel-compose`), and enabled `useLegacyPackaging = false` after verifying ≥16 KB ELF alignment across all packaged `.so` libraries including JNA `libjnidispatch.so`.
- Wired `MainShellViewModel` and `RoomLobbyViewModel` into `MainShellScreen` and `RoomLobbyScreen` to preserve catalog, rooms, profile, chat, and latency state across configuration changes and recompositions.
- Split pure DOM SVG descriptor parsing (`parseDiceBearSvgDescriptors`) in `DiceBearPixelArt` so `AvatarRandomizerTest` runs deterministically in standard JVM unit tests.
- Refactored `VoiceAudioManager` capture/playback loops into focused helpers, wrapped long lines in `WikiHelpScreen`, fixed Kotlin deprecation/nullability warnings (`ProfileComponents`, `GameRankingScreen`, `MainShellScreen`, `RankingsScreen`), and resolved all `cargo clippy --all-targets -- -D warnings` diagnostics across the Rust workspace.
- Replaced the external YouTube browser intent in `GameDetailScreen` with an in-app 16:9 embedded player dialog (`YouTubeEmbedPlayerDialog` using `youtube-nocookie.com/embed`) with automatic `WebView` cleanup on dismiss and a secondary "Abrir en YouTube" fallback button.

### Security
- Added APK signing certificate SHA-256 verification and anti-downgrade `versionCode` checks in `AppUpdateManager.installApk()`, enforced strict HTTPS-only URLs in `RemoteImageCache`, scoped `@Serializable` ProGuard rules to `dog.bald.arcade.**`, and extended `ErrorUtils.toUserMessage()` token redaction (`x-apikey`, OAuth tokens).

## [0.5.0] - 2026-11-27

### Fixed
- Fixed `submit_high_score` and `claim_pending_replay_verifications` in Supabase (`051_fix_zstd_replay_rpc_regex.sql`) rejecting `.bsv.zst` replays with `invalid_replay_path`, preserved `current_score` from dropping to `0` on the Continue/Game Over screen in `apply_leaderboard_frame`, and added `score_submit_trace` + Crashlytics breadcrumbs in `GameActivity.submitScoreWithReplay`.
- Fixed `.bsv.zst` replay uploads failing in Supabase Storage by adding `application/zstd` to `storage.buckets.allowed_mime_types` for the `replays` bucket (`050_allow_zstd_mime_type.sql`), restoring automatic immediate replay synchronization.
- Fixed 1CC leaderboard score submission failing on the Continue/Game Over screen in games that clear score RAM before or on the `SUB` trigger frame (such as *The Simpsons*) by falling back to `best_session_score` in `apply_leaderboard_frame` when `triggered_score` is `0`, covered by `publishes_best_session_score_when_triggered_score_is_zero_on_continue`.

### Removed
- Removed the offline replay/score queue (`PendingScoreQueue`), the in-game `"Récord guardado offline (...)"` floating notice in `GameActivity`, and the `"récord pendiente / SINCRONIZAR"` banner (`PendingScoresBanner`) from `ProfileScreen` in favor of direct automatic replay synchronization.
- Fixed `GameLeaderboardSheet` displaying outdated player avatars by adding `avatar_seed` to `LeaderboardEntryDto` and passing `entry.avatarSeed` (falling back to `entry.username`) to `DiceBearPixelArtAvatar`, prevented `AUDITORÍA`/`✓ VERIF.`/`TÚ` badges from wrapping onto multiple lines, and aligned the `"TU POSICIÓN ACTUAL"` row with replay playback actions.
- Fixed `scripts/verify-replays-worker.py` ROM lookup failing with `HTTP 400 Bad Request` by querying `ipfs_cid,system` instead of the non-existent `rom_url` column and downloading ROMs from IPFS gateways with fallback.

### Changed
- Migrated deterministic replay compression from `gzip` (`.bsv.gz`) to **Zstandard** (`.bsv.zst`, level 3) in `balddog-core` (`ReplayRecorder` / `SessionCommand::ExportReplay`), `ArcadeRepository.uploadReplay`, `GameActivity`, `verify-replays-worker.py`, and Supabase Storage RLS (`049_support_zstd_replays.sql`), while preserving full backward-compatible playback and verification for legacy `.bsv.gz` replays via magic-byte auto-detection.
- Removed separate BIOS fetching and IPFS download flow (`GameBiosDto`, `fetchBios`, `biosId` handling in `IpfsRomManager`) since catalog ROMs already bundle any required BIOS files inside their `.zip` archives.
- Rotated the official release signing keystore (`.cache/balddog-release.keystore`, RSA 4096), backed up signing credentials in `local.properties`, synchronized GitHub Actions Secrets, and updated `assetlinks.json` with the new SHA-256 fingerprint.
- Pinned all GitHub Actions in `.github/workflows/verify-replays.yml` (`actions/checkout`, `actions/cache`, `dtolnay/rust-toolchain`, `Swatinem/rust-cache`) to full commit SHAs to satisfy OpenSSF Scorecard `Pinned-Dependencies` checks.
- Improved replay seeking UX with an in-memory keyframe cache (`ReplayKeyframeCache` every 300 frames, up to 60 states) in `balddog-core` for faster forward/backward jumps, plus an `Avanzando...` progress indicator in `ReplayHudOverlay` while seeking is active.

### Added
- Deep Firebase Crashlytics and Firebase Performance Monitoring instrumentation across `IpfsRomManager` (`ipfs_rom_download_trace`), `ExitSyncCoordinator` (`exit_sync_trace`), `ArcadeRepository` (`catalog_fetch_trace`, `room_create_trace`, `replay_upload_trace`), `ReplayVideoExporter` (`replay_video_export_trace`), `VoiceAudioManager`, `LanNsdManager`, and `AuthScreen`, with metric support and attribute sanitization in `PerformanceHelper`, PII-free error helpers in `CrashlyticsHelper`, and zero impact on the 60fps emulation or real-time audio loops.
- Comprehensive Firebase Analytics (GA4) instrumentation across `AuthScreen`, `MainShellScreen` (tabs, overlays, catalog search/filters, ROM downloads), `GameActivity` (1CC score submissions, new records, in-game quick menu, media exports, replay controls), `RoomLobbyScreen`, `PublicProfileScreen`, `FollowListScreen`, and `AppUpdateManager`, with parameter sanitization (`AnalyticsHelper.sanitizeParam`), `AnalyticsHelperTest`, and unified Web+Android taxonomy in `docs/ANALYTICS.md`.
- Quick Matchmaking system (`048_matchmaking_and_room_bans.sql`, `QuickMatchmakingCard`, `MatchmakingPolicy`) with atomic public `waiting`-room backfill (prioritizing most populated, then oldest), 25s heartbeat, Supabase Realtime + fallback queue matching, floating `MatchmakingMiniBanner` across tabs, and `GameDetailScreen` quick-match shortcut.
- Live matchmaking and active-player metrics (`get_matchmaking_stats()`) refreshed every 12s in the Rooms tab and displayed alphabetically per game.
- Per-room host ban support (`ban_room_player` RPC + `banned_user_ids`), automatic host promotion on waiting-room leave, automatic closing of empty rooms, and automatic background BIOS+ROM download with progress bar on the Lobby Ready button.
- Android App Links (`https://bald.dog/room/<uuid>` and `balddog://room/<uuid>`) with eligibility checks, room-switch confirmation, and Firebase Analytics/Crashlytics/Performance instrumentation.
- Global navigation links to `GameDetailScreen` from the game catalog (`ArcadeGameCard`), `RankingsScreen`, `GameRankingScreen`, `ProfileScreen`, `PublicProfileScreen`, and `RoomLobbyScreen` whenever a game cover or title is tapped.
- Automated serverless replay verification pipeline via GitHub Actions (`.github/workflows/verify-replays.yml`), Linux deterministic FBNeo build script (`scripts/build-fbneo-linux.sh`), and on-demand ROM fetching in `scripts/verify-replays-worker.py`.
- Comprehensive replay verification architecture and operations guide in `docs/REPLAY_VERIFICATION.md`.

## [0.4.0] - 2026-11-27

### Added
- Deep Firebase Crashlytics and Firebase Performance Monitoring instrumentation across `IpfsRomManager` (`ipfs_rom_download_trace`), `ExitSyncCoordinator` (`exit_sync_trace`), `ArcadeRepository` (`catalog_fetch_trace`, `room_create_trace`, `replay_upload_trace`), `ReplayVideoExporter` (`replay_video_export_trace`), `VoiceAudioManager`, `LanNsdManager`, and `AuthScreen`, with metric support and attribute sanitization in `PerformanceHelper`, PII-free error helpers in `CrashlyticsHelper`, and zero impact on the 60fps emulation or real-time audio loops.
- Comprehensive Firebase Analytics (GA4) instrumentation across `AuthScreen`, `MainShellScreen` (tabs, overlays, catalog search/filters, ROM downloads), `GameActivity` (1CC score submissions, new records, in-game quick menu, media exports, replay controls), `RoomLobbyScreen`, `PublicProfileScreen`, `FollowListScreen`, and `AppUpdateManager`, with parameter sanitization (`AnalyticsHelper.sanitizeParam`), `AnalyticsHelperTest`, and unified Web+Android taxonomy in `docs/ANALYTICS.md`.
- Certified 1CC `rcheevos` leaderboard `score_config` expressions (`043_seed_tmnt_snowbro2_pbobble_score_configs.sql`) and lifecycle unit tests in `leaderboard.rs` for *TMNT: Turtles in Time* (`tmnt2`: `0x00B0` / `b0x 0104`), *Teenage Mutant Ninja Turtles* (`tmnt`: `0x00A0` / `b0x 0104`), *Snow Bros. 2: With New Elves* (`snowbro2`: `0x00DE` / `0x00DA..0x00DC`), and *Puzzle Bobble / Bust-A-Move* (`pbobble`: `0x26E4` / `0x7058..0x705A`), verified against headless `.bsv.gz` replays with `verify_replay`.

### Fixed
- Fixed Snow Bros. 1 (`snowbros`) P1 `rcheevos` leaderboard score extraction in `leaderboard.rs` and Supabase (`046_fix_snowbros_score_config_1580.sql`) to read `0x1580..0x1583` in word-swapped BCD (`bcd4_sw`) with an initial-zero `STA` guard (`0x 1580=0_0x 1582=0`) to avoid boot RAM-test false triggers.
- Fixed Metal Slug 3 (`mslug3`) P1 `rcheevos` leaderboard score extraction in `leaderboard.rs` and Supabase (`044_fix_mslug3_score_config_bcd4_sw.sql`) to read `0xED18..0xED1B` in word-swapped BCD (`bcd4_sw`) instead of static `0xF04C..0xF04F`.
- Fixed `DiceBearPixelArtAvatar` SVG parsing (`parseDiceBearSvgLayers`) to resolve `<defs><g id="...">` groups and `<use transform="translate(x y)" href="#...">` references from DiceBear 11.x SVGs, preventing avatar parts from rendering stacked at `(0, 0)` and ensuring the **ALEATORIO** button in `EditProfileDialog` updates the avatar cleanly.
- Hardened `CoinTracker` in `balddog-core` (`session.rs`) to count `RETRO_COIN_MASK` edges across P1–P4 from frame 0 (boot, title screen, character select, active gameplay, and continue screen), immediately disqualifying ranked 1CC sessions when 2+ credits are inserted at any point and keeping scores permanently frozen after a continue; updated the multi-credit notice in `GameActivity.kt`.
- Fixed P1 `rcheevos` leaderboard score extraction in `leaderboard.rs` and Supabase (`039`–`042`) for `ddragon2` (`0x03EB..0x03EC`), `mslug3` (`0xF04C..0xF04F`), `snowbros` (`0x0D70..0x0D73`), and `tumblep` (`0x3D04`), verified against real `.bsv.gz` replays and unit tests.
- Fixed netplay NVRAM desync (`clear_deterministic_nvram`), stale `audio_scratch` replay in `take_audio_samples()`, `ReplayRecorder` cutoff after 1CC disqualification, `SeekReplay` leaderboard evaluation, `pending_submit_score` compare-exchange race, and `GgrsEvent::Synchronized` exposure for 0ms LAN sync.
- Fixed `GameActivity` `configChanges` (`screenLayout|smallestScreenSize|uiMode|density`), `rom_startup_trace` leak, transient `fetchRoomById` netplay disconnects, and `LaunchedEffect(Unit)` polling.

### Performance
- Moved game cover images (`public.games.cover_url`) from Pinata IPFS back to Supabase Storage (`covers` public bucket, `046_supabase_storage_covers.sql`, `scripts/upload-covers-supabase.py`) for faster catalog loading, while keeping ROMs (`ipfs_cid`) and secondary detail gallery images on IPFS.
- Optimized `GameCoverImage` with shared `OkHttpClient`, in-flight deduplication, atomic disk writes, `inSampleSize` downsampling, and KB-bounded `LruCache`.
- Parallelized `MainShellScreen.refreshAll()` with `coroutineScope { async ... }` and skipped Opus decoding when voice `listen_enabled` is false.
- Added `-Wl,-z,max-page-size=16384` to `scripts/build-rust.sh` for 16 KB page alignment.

### Added
- Deep Firebase Crashlytics and Firebase Performance Monitoring instrumentation across `IpfsRomManager` (`ipfs_rom_download_trace`), `ExitSyncCoordinator` (`exit_sync_trace`), `ArcadeRepository` (`catalog_fetch_trace`, `room_create_trace`, `replay_upload_trace`), `ReplayVideoExporter` (`replay_video_export_trace`), `VoiceAudioManager`, `LanNsdManager`, and `AuthScreen`, with metric support and attribute sanitization in `PerformanceHelper`, PII-free error helpers in `CrashlyticsHelper`, and zero impact on the 60fps emulation or real-time audio loops.
- Comprehensive Firebase Analytics (GA4) instrumentation across `AuthScreen`, `MainShellScreen` (tabs, overlays, catalog search/filters, ROM downloads), `GameActivity` (1CC score submissions, new records, in-game quick menu, media exports, replay controls), `RoomLobbyScreen`, `PublicProfileScreen`, `FollowListScreen`, and `AppUpdateManager`, with parameter sanitization (`AnalyticsHelper.sanitizeParam`), `AnalyticsHelperTest`, and unified Web+Android taxonomy in `docs/ANALYTICS.md`.
- Added in-app **Eliminar cuenta** flow in `ProfileScreen` and legal links (`https://bald.dog/privacy`, `https://bald.dog/terms`).

### Changed
- Redesigned the avatar card in `EditProfileDialog` by removing the redundant `"AVATAR PIXEL-ART"` / `"Generado al azar"` text block, enlarging the avatar preview (`76.dp` container / `66.dp` image), and updating the button to `"CAMBIAR AVATAR"` with a `"Genera un nuevo avatar al azar"` caption.
- Removed the recurring in-game `"¡Nuevo récord personal: ...!"` floating notice in `GameActivity` during score submissions while keeping score submission, offline queuing, and logging intact.
- Simplified `ArcadeGameCard` in the catalog by moving player count (`SportsEsports` icon) and ROM size (`Storage` icon) into the cover image overlay, removing the `CO-OP` badge, and leaving only the ROM title and primary action button in the card body.
- Added immediate loading indicator (`ABRIENDO...`) and double-tap protection on the catalog **JUGAR** button (`ArcadeGameCard` / `CatalogTab`) when launching a downloaded game.
- Aligned `DiceBearPixelArtAvatar` with DiceBear `11.x/pixel-art` (`api.dicebear.com/11.x/pixel-art/svg`) using `ktor-client-okhttp` with in-memory + disk SVG caching and offline v9.4.2 fallback so avatars match `bald.dog` identically.
- Migrated all game cover images (`cover_url`) from bundled `assets/covers/*.webp` to Pinata IPFS (`public.games.cover_url`), refactored `GameCoverImage` and `RemoteImage` to share a unified memory + disk cache (`RemoteImageCache`), and removed local cover assets from the APK.

### Added
- Deep Firebase Crashlytics and Firebase Performance Monitoring instrumentation across `IpfsRomManager` (`ipfs_rom_download_trace`), `ExitSyncCoordinator` (`exit_sync_trace`), `ArcadeRepository` (`catalog_fetch_trace`, `room_create_trace`, `replay_upload_trace`), `ReplayVideoExporter` (`replay_video_export_trace`), `VoiceAudioManager`, `LanNsdManager`, and `AuthScreen`, with metric support and attribute sanitization in `PerformanceHelper`, PII-free error helpers in `CrashlyticsHelper`, and zero impact on the 60fps emulation or real-time audio loops.
- Comprehensive Firebase Analytics (GA4) instrumentation across `AuthScreen`, `MainShellScreen` (tabs, overlays, catalog search/filters, ROM downloads), `GameActivity` (1CC score submissions, new records, in-game quick menu, media exports, replay controls), `RoomLobbyScreen`, `PublicProfileScreen`, `FollowListScreen`, and `AppUpdateManager`, with parameter sanitization (`AnalyticsHelper.sanitizeParam`), `AnalyticsHelperTest`, and unified Web+Android taxonomy in `docs/ANALYTICS.md`.
- Added `GameDetailScreen` (`GameDetailHeader`, `GameDetailGallery`, `GameDetailSpecsCard`, `GameDetailHistoryCard`) in Android to display full Arcade Database metadata, IPFS image gallery, hardware specs, history, and YouTube gameplay links, instrumented with `AnalyticsHelper`, `CrashlyticsHelper`, and `PerformanceHelper`.
- Expanded `GameDto` with 22 Arcade Database metadata and IPFS media fields (`manufacturer`, `year`, `genre`, `serie`, `players`, `nplayers`, `input_controls`, `input_buttons`, `buttons_colors`, `history`, `youtube_video_id`, and IPFS gallery URLs) plus `AnalyticsHelper` / `CrashlyticsHelper` instrumentation for ROM detail views.
- Centralized `PerformanceHelper` (`dog.bald.arcade.diagnostics.PerformanceHelper`) wrapping Firebase Performance Monitoring (`firebase-perf`) with custom traces (`rom_startup_trace`, `netplay_sync_trace`) in `GameActivity`.
- Centralized `AnalyticsHelper` (`dog.bald.arcade.diagnostics.AnalyticsHelper`) wrapping Google Analytics for Firebase (`firebase-analytics`) without PII, initialized in `BalddogApplication` and tracking `game_launch` and `game_session_end` in `GameActivity`.

### Security
- Hardened Supabase RPCs and RLS (`037`, `038`): idempotent `update_room_slot('leave')`, preserved guest `ready` state on `'claim'`, anonymous signup block and username collision handling in `handle_new_user()`, closed direct `rooms` UPDATE DML, enforced `is_private` across public/leaderboard RPCs, added partial indexes, and revoked `PUBLIC` execute on `cleanup_stale_rooms()`.
- Hardened `send-welcome-email` Edge Function against HTML injection and TOCTOU duplicate sends, and added `delete-account` Edge Function for in-app account & replay deletion.
- Enforced strict BSV1 replay verification (`from_gzip_file_strict`, 16 MiB gzip cap, no embedded `initial_state` or `rom_crc32=0` bypass) and aligned `scripts/verify-replays-worker.py` with migration `023` parameters and `error` status mapping.
- Removed plaintext `SharedPreferences` fallback in `EncryptedSessionManager`, required `.sha256` verification in `AppUpdateManager`, and removed the blanket R8 `-keep class dog.bald.arcade.**` rule in `proguard-rules.pro`.
- Added `LICENSE` (MIT) and `cargo test` execution in `.github/workflows/quality.yml` (resolving OpenSSF Scorecard `License` and `CI-Tests`).
- Pinned all GitHub Actions in `.github/workflows/*.yml` to full commit SHAs (resolving OpenSSF Scorecard `Pinned-Dependencies`).
- Added `SECURITY.md` with vulnerability reporting policy and supported versions.
- Scoped `permissions` in `.github/workflows/release.yml` to `read-all` globally and job-level write permissions only on `build-and-release`.

## [0.3.0] - 2026-11-26

### Changed
- Upgraded Android toolchain and SDK BOMs: Gradle Wrapper `9.9.2`, Android Gradle Plugin `9.5.3` (with built-in Kotlin and `compileSdk` `37.2`), Kotlin plugins `2.4.21`, Jetpack Compose BOM `2026.11.01`, Supabase BOM `3.9.0` (migrating `EncryptedSessionManager` to `loadSession()` / `loadSessionOrNull()`), and Firebase BOM `35.2.0`.
- Updated Rust dependencies in `rust/balddog-core/Cargo.toml` (`png` 0.18.1, `libloading` 0.9.1, `pollster` 1.0.3, `ringbuf` 0.6.0) with all unit tests passing.
- Updated GitHub Actions dependencies in `.github/workflows/release.yml` (`gradle/actions` v6, `actions/cache` v6, `actions/setup-java` v6, `actions/attest-build-provenance` v4, `softprops/action-gh-release` v3) and `cc` crate (`1.11.3`) in `rust/Cargo.lock`.
- Replaced horizontal scrolling `LazyRow` catalog filters with a full-width non-scrolling `Row` of square-bordered `CatalogFilterChip` items (`Nuevos`, `Más descargados`, `Más jugados`, `Biblioteca`) in `MainShellScreen.kt`.
- Removed residual anonymous/guest accounts (`is_anonymous = true`) and enforced registered-only user accounts across the platform (`028_public_web_stats_rpc.sql`).

### Added
- Deep Firebase Crashlytics and Firebase Performance Monitoring instrumentation across `IpfsRomManager` (`ipfs_rom_download_trace`), `ExitSyncCoordinator` (`exit_sync_trace`), `ArcadeRepository` (`catalog_fetch_trace`, `room_create_trace`, `replay_upload_trace`), `ReplayVideoExporter` (`replay_video_export_trace`), `VoiceAudioManager`, `LanNsdManager`, and `AuthScreen`, with metric support and attribute sanitization in `PerformanceHelper`, PII-free error helpers in `CrashlyticsHelper`, and zero impact on the 60fps emulation or real-time audio loops.
- Comprehensive Firebase Analytics (GA4) instrumentation across `AuthScreen`, `MainShellScreen` (tabs, overlays, catalog search/filters, ROM downloads), `GameActivity` (1CC score submissions, new records, in-game quick menu, media exports, replay controls), `RoomLobbyScreen`, `PublicProfileScreen`, `FollowListScreen`, and `AppUpdateManager`, with parameter sanitization (`AnalyticsHelper.sanitizeParam`), `AnalyticsHelperTest`, and unified Web+Android taxonomy in `docs/ANALYTICS.md`.
- Public read-only Supabase RPC `get_public_web_profile(p_username)` for web user profile pages (`/u/[username]`), respecting `is_private` and enriching 1CC high scores with replay playback metadata (`031_public_web_profile_rpc.sql`).
- Automatic idempotent welcome email delivery (`send-welcome-email` Edge Function via Resend) triggered on first profile load for newly registered users (email sign-up and Google OAuth), tracked with `public.profiles.welcome_email_sent` (`029_welcome_email_sent_flag.sql`).
- Public read-only Supabase RPC `get_public_arcade_stats()` for aggregated landing page metrics and Top 6 game rankings (`028_public_web_stats_rpc.sql`).

### Fixed
- Fixed *Metal Slug 3* (`mslug3`) and *Snow Bros.* (`snowbros`) leaderboard `score_config` expressions to read 4-byte Big-Endian BCD scores at `0xED16..0xED19` and `0x1403..0x1406` respectively (`033_fix_mslug3_and_snowbros_score_config.sql`).
- Fixed *The Simpsons* (`simpsons`) leaderboard `score_config` to read the 16-bit Big-Endian BCD enemy-defeat counter at `0x11D4..0x11D5` (`VAL:A:b0xH11D4*100_M:b0xH11D5`) instead of the spurious `0xX1B04` address, and cleared prior invalid scores (`032_fix_simpsons_score_config.sql`).
- Reactive Supabase `SessionStatus` observation in `MainActivity` with `ProfileCache` persistence and neutral `ArcadeAvatarOrPlaceholder` fallback, preventing wrong avatars or lost user data when minimizing/reopening the app.
- Google OAuth flow in `AuthScreen` now waits for the `dog.bald.arcade://login-callback` deeplink instead of navigating prematurely to the catalog without an active session.
- `NewRecordDialog` now triggers only when returning from `GameActivity` (`ActivityResultContracts.StartActivityForResult`) with initial scores loaded, preventing false-positive record modals on Google login or app resume.

## [0.2.0] - 2026-11-25

### Added
- Deep Firebase Crashlytics and Firebase Performance Monitoring instrumentation across `IpfsRomManager` (`ipfs_rom_download_trace`), `ExitSyncCoordinator` (`exit_sync_trace`), `ArcadeRepository` (`catalog_fetch_trace`, `room_create_trace`, `replay_upload_trace`), `ReplayVideoExporter` (`replay_video_export_trace`), `VoiceAudioManager`, `LanNsdManager`, and `AuthScreen`, with metric support and attribute sanitization in `PerformanceHelper`, PII-free error helpers in `CrashlyticsHelper`, and zero impact on the 60fps emulation or real-time audio loops.
- Comprehensive Firebase Analytics (GA4) instrumentation across `AuthScreen`, `MainShellScreen` (tabs, overlays, catalog search/filters, ROM downloads), `GameActivity` (1CC score submissions, new records, in-game quick menu, media exports, replay controls), `RoomLobbyScreen`, `PublicProfileScreen`, `FollowListScreen`, and `AppUpdateManager`, with parameter sanitization (`AnalyticsHelper.sanitizeParam`), `AnalyticsHelperTest`, and unified Web+Android taxonomy in `docs/ANALYTICS.md`.
- Dynamic SemVer versioning (`-PversionName` / `-PversionCode` and environment variables) in `app/build.gradle.kts`.
- Consistent release signing configuration supporting `ANDROID_KEYSTORE_*` environment variables and `local.properties` fallback.
- Automated GitHub Actions release pipeline with SLSA build provenance attestation and informative VirusTotal API v3 scanning.
- Continuous security workflows (`cargo-audit`, GitHub CodeQL, and Dependabot).
- In-app updater (`AppUpdateManager`) with SHA-256 verification and Profile screen integration.

### Fixed
- Fixed *Metal Slug 3* (`mslug3`) and *Snow Bros.* (`snowbros`) leaderboard `score_config` expressions to read 4-byte Big-Endian BCD scores at `0xED16..0xED19` and `0x1403..0x1406` respectively (`033_fix_mslug3_and_snowbros_score_config.sql`).
- Fixed *The Simpsons* (`simpsons`) leaderboard `score_config` to read the 16-bit Big-Endian BCD enemy-defeat counter at `0x11D4..0x11D5` (`VAL:A:b0xH11D4*100_M:b0xH11D5`) instead of the spurious `0xX1B04` address, and cleared prior invalid scores (`032_fix_simpsons_score_config.sql`).
- Bottom navigation bar tab switching desynchronization with `HorizontalPager` in `MainShellScreen.kt`.

## [0.1.0] - 2026-11-25

### Added
- Deep Firebase Crashlytics and Firebase Performance Monitoring instrumentation across `IpfsRomManager` (`ipfs_rom_download_trace`), `ExitSyncCoordinator` (`exit_sync_trace`), `ArcadeRepository` (`catalog_fetch_trace`, `room_create_trace`, `replay_upload_trace`), `ReplayVideoExporter` (`replay_video_export_trace`), `VoiceAudioManager`, `LanNsdManager`, and `AuthScreen`, with metric support and attribute sanitization in `PerformanceHelper`, PII-free error helpers in `CrashlyticsHelper`, and zero impact on the 60fps emulation or real-time audio loops.
- Comprehensive Firebase Analytics (GA4) instrumentation across `AuthScreen`, `MainShellScreen` (tabs, overlays, catalog search/filters, ROM downloads), `GameActivity` (1CC score submissions, new records, in-game quick menu, media exports, replay controls), `RoomLobbyScreen`, `PublicProfileScreen`, `FollowListScreen`, and `AppUpdateManager`, with parameter sanitization (`AnalyticsHelper.sanitizeParam`), `AnalyticsHelperTest`, and unified Web+Android taxonomy in `docs/ANALYTICS.md`.
- Initial release of **bald.dog ARCADE** (`dog.bald.arcade`) for Android (`arm64-v8a`).
- Rust core (`balddog-android` / `balddog-core`) with Libretro + FinalBurn Neo (`libfbneo_libretro.so`).
- P2P Netplay with GGRS rollback, dual-candidate endpoint resolution, and voice chat.
- 1CC leaderboards, replay recording/playback, and Firebase Crashlytics NDK diagnostics.

[Unreleased]: https://github.com/balddogarcade/Balddog-Android-App/compare/v0.7.8...HEAD
[0.7.8]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.7.8
[0.7.7]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.7.7
[0.7.6]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.7.6
[0.7.5]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.7.5
[0.7.4]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.7.4
[0.7.3]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.7.3
[0.6.7]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.6.7
[0.6.6]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.6.6
[0.6.5]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.6.5
[0.6.4]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.6.4
[0.6.3]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.6.3
[0.6.2]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.6.2
[0.6.1]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.6.1
[0.6.0]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.6.0
[0.5.0]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.5.0
[0.4.0]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.4.0
[0.3.0]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.3.0
[0.2.0]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.2.0
[0.1.0]: https://github.com/balddogarcade/Balddog-Android-App/releases/tag/v0.1.0
