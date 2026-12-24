# Graph Report - TeaSup  (2026-12-25)

## Corpus Check
- 71 files · ~77,934 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: .proto 5, (none) 2, .toml 2)

## Summary
- 965 nodes · 1868 edges · 47 communities (32 shown, 15 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 85 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `e0803a0f`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- constants.rs
- transport/src/lib.rs
- capture/src/lib.rs
- crypto/src/lib.rs
- discovery/src/lib.rs
- reconcile.rs
- service/src/monitor.rs
- MasterCore
- catalog.rs
- session.rs
- video/src/lib.rs
- service/src/monitor.rs
- error.rs
- tauri.conf.json
- teasup-common
- master-core/src/lib.rs
- limits.rs
- default.json
- createCard
- ipc/src/lib.rs
- Connection
- wol.rs
- cli/src/main.rs
- IpcFrame
- settings.js
- control.js
- service/src/monitor.rs
- ControlInput
- master/src/main.rs
- service/src/lib.rs
- cli/src/main.rs
- protocol/src/lib.rs
- .from
- ProtocolError

## God Nodes (most connected - your core abstractions)
1. `MasterCore` - 38 edges
2. `Module` - 26 edges
3. `AppState` - 25 edges
4. `Identity` - 20 edges
5. `Action` - 19 edges
6. `LockMode` - 17 edges
7. `AgentEntry` - 15 edges
8. `serve_connection()` - 15 edges
9. `Reconcile` - 15 edges
10. `BgraFrame` - 15 edges

## Surprising Connections (you probably didn't know these)
- `master_ping_roundtrip()` --calls--> `server_endpoint()`  [INFERRED]
  crates/master-core/tests/master.rs → crates/transport/src/lib.rs
- `spawn_server()` --calls--> `load_identities()`  [INFERRED]
  crates/service/tests/ping.rs → crates/service/src/lib.rs
- `relay()` --calls--> `encode()`  [INFERRED]
  crates/service/src/monitor.rs → crates/service/src/lib.rs
- `serve_connection()` --references--> `Reconcile`  [INFERRED]
  crates/service/src/lib.rs → crates/service/src/reconcile.rs
- `spawn_server()` --calls--> `serve_connection()`  [INFERRED]
  crates/service/tests/ping.rs → crates/service/src/lib.rs

## Import Cycles
- 1-file cycle: `crates/capture/src/lib.rs -> crates/capture/src/lib.rs`
- 2-file cycle: `crates/video/src/ffmpeg.rs -> crates/video/src/lib.rs -> crates/video/src/ffmpeg.rs`

## Communities (47 total, 15 thin omitted)

### Community 0 - "constants.rs"
Cohesion: 0.02
Nodes (85): ANNOTATE, AUTH_OK, BLOCK_APP, BLOCK_DOMAIN, BLOCK_INTERNET, BROADCAST, CANCEL, CAPTURE (+77 more)

### Community 1 - "transport/src/lib.rs"
Cohesion: 0.06
Nodes (27): TlsIdentity, allowed_masters_file_overrides_pinned_master(), input_ask(), quic_service_ping_roundtrip(), spawn_server(), unknown_master_key_gets_auth_denied(), algs(), authenticate() (+19 more)

### Community 2 - "capture/src/lib.rs"
Cohesion: 0.06
Nodes (10): Capturer, desktop_dxgi(), DxgiCapturer, every_monitor_is_capturable(), monitor_list_is_consistent(), MonitorInfo, monitors(), outputs() (+2 more)

### Community 3 - "crypto/src/lib.rs"
Cohesion: 0.07
Nodes (16): dpapi_roundtrip(), protect(), unprotect(), Error, hex_encode(), Identity, pkcs8_ed25519(), PublicKey (+8 more)

### Community 4 - "discovery/src/lib.rs"
Cohesion: 0.07
Nodes (26): AgentAnnouncement, BROADCAST_MAGIC, BROADCAST_PORT, browse(), default_broadcast_addr(), discover_broadcast(), register(), SERVICE_TYPE (+18 more)

### Community 5 - "reconcile.rs"
Cohesion: 0.09
Nodes (21): LockMode, Opaque, Transparent, clear_state(), Held, invalid_state_file_means_unlocked(), lock_without_session_keeps_state_and_reports_pending(), persisted_lock_is_restored_as_pending() (+13 more)

### Community 7 - "MasterCore"
Cohesion: 0.17
Nodes (6): AgentEntry, CatalogEntry, discover_agents(), MasterCore, PingResult, start_capture()

### Community 8 - "catalog.rs"
Cohesion: 0.16
Nodes (16): addresses(), mac_bytes(), macs(), normalize_mac(), validate_address(), atomic_replace(), Catalog, CatalogEntry (+8 more)

### Community 9 - "session.rs"
Cohesion: 0.11
Nodes (12): new_ring(), SharedRing, SLOT_ALIGN, OwnedHandle, spawn_in_session(), spawn_worker(), winlogon_pid(), winlogon_pid_is_session_scoped() (+4 more)

### Community 10 - "video/src/lib.rs"
Cohesion: 0.06
Nodes (23): ffmpeg_probe(), FfmpegEncoder, bgra_to_rgb(), BgraFrame, Decoder, downscale_bgra(), Encoder, jpeg_roundtrip_keeps_dimensions() (+15 more)

### Community 11 - "service/src/monitor.rs"
Cohesion: 0.19
Nodes (8): Active, active_slot(), ActiveGuard, clear_active(), error_response(), request(), set_active(), SLOT

### Community 12 - "error.rs"
Cohesion: 0.07
Nodes (17): load_toml(), parse_toml(), Error, Config, Crypto, Internal, InvalidInput, Io (+9 more)

### Community 13 - "tauri.conf.json"
Cohesion: 0.13
Nodes (14): app, security, windows, withGlobalTauri, build, frontendDist, bundle, active (+6 more)

### Community 14 - "teasup-common"
Cohesion: 0.45
Nodes (13): teasup-capture, teasup-cli, teasup-common, teasup-crypto, teasup-discovery, teasup-ipc, teasup-master, teasup-master-core (+5 more)

### Community 15 - "master-core/src/lib.rs"
Cohesion: 0.20
Nodes (7): default_port(), decode_media(), encode_media(), Monitor, parse_addr(), recv_media(), parse_addr_works()

### Community 16 - "limits.rs"
Cohesion: 0.29
Nodes (6): CLIPBOARD_MAX, CONTROL_MAX, FILE_CHUNK, MAX_STREAMS, MEDIA_MAX, PROTOCOL_VERSION

### Community 17 - "default.json"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 18 - "createCard"
Cohesion: 0.47
Nodes (3): byId(), createCard(), refresh()

### Community 19 - "ipc/src/lib.rs"
Cohesion: 0.08
Nodes (7): accept(), client_pid(), connect_client(), create_server(), current_user_sid(), PIPE_FRAME_MAX, wide()

### Community 24 - "Connection"
Cohesion: 0.24
Nodes (6): command(), Control, input_lock_state(), lock_input(), send_request(), unlock_input()

### Community 25 - "wol.rs"
Cohesion: 0.23
Nodes (8): select_broadcast(), WolResult, InterfaceInfo, list_interfaces(), magic_packet(), packet_layout(), send_magic_packet(), list_interfaces()

### Community 26 - "cli/src/main.rs"
Cohesion: 0.06
Nodes (32): Module, Capture, Chat, Classroom, Clipboard, Demo, Desktop, Discovery (+24 more)

### Community 27 - "IpcFrame"
Cohesion: 0.33
Nodes (7): decode_ipc(), encode_ipc(), recv_frame(), recv_output(), send_frame(), ipc_frame_codec_roundtrip(), ipc_pipe_roundtrip()

### Community 28 - "settings.js"
Cohesion: 0.57
Nodes (6): addRow(), byId(), catalog, collectEntries(), load(), loadIfaces()

### Community 29 - "control.js"
Cohesion: 0.18
Nodes (18): byId(), ctx, flushMoves(), KEYMAP, lockInput(), lockLabel(), lockStateEl, queueMove() (+10 more)

### Community 30 - "service/src/monitor.rs"
Cohesion: 0.32
Nodes (4): call(), is_interactive(), relay(), start()

### Community 31 - "ControlInput"
Cohesion: 0.39
Nodes (6): ControlInput, Key, MouseButton, MouseMove, Wheel, send_input()

### Community 32 - "master/src/main.rs"
Cohesion: 0.13
Nodes (25): ConnectionSettings, add_agent(), agent_addr(), apply_catalog(), AppState, control(), control_input(), ControlSlot (+17 more)

### Community 33 - "service/src/lib.rs"
Cohesion: 0.05
Nodes (19): master_ping_roundtrip(), Auth, decode(), denied(), dispatch(), encode(), input_dispatch(), listen() (+11 more)

### Community 35 - "cli/src/main.rs"
Cohesion: 0.29
Nodes (9): connect_agent(), flag(), flag_num(), flag_string(), load_or_create(), main(), request(), response_payload() (+1 more)

### Community 37 - "protocol/src/lib.rs"
Cohesion: 0.07
Nodes (26): decode_frame(), encode_frame(), FrameError, Io, TooLarge, Truncated, read_frame(), teasup_common::Error (+18 more)

### Community 40 - "ProtocolError"
Cohesion: 0.50
Nodes (4): Error, ProtocolError, Empty, TooLarge

## Knowledge Gaps
- **46 isolated node(s):** `Transparent`, `Opaque`, `Control`, `Monitor`, `Control` (+41 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 362 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **15 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Module` connect `cli/src/main.rs` to `constants.rs`, `service/src/lib.rs`, `transport/src/lib.rs`, `cli/src/main.rs`, `protocol/src/lib.rs`, `reconcile.rs`, `master-core/src/lib.rs`?**
  _High betweenness centrality (0.091) - this node is a cross-community bridge._
- **What connects `Transparent`, `Opaque`, `Control` to the rest of the system?**
  _46 weakly-connected nodes found - possible missing edges._
- **Should `constants.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.023255813953488372 - nodes in this community are weakly interconnected._
- **Why does `Action` connect `protocol/src/lib.rs` to `constants.rs`, `service/src/lib.rs`, `transport/src/lib.rs`, `cli/src/main.rs`, `reconcile.rs`, `master-core/src/lib.rs`, `cli/src/main.rs`?**
  _High betweenness centrality (0.078) - this node is a cross-community bridge._
- **Should `transport/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05664556962025316 - nodes in this community are weakly interconnected._
- **Why does `Error` connect `crypto/src/lib.rs` to `constants.rs`, `session.rs`, `video/src/lib.rs`, `error.rs`?**
  _High betweenness centrality (0.077) - this node is a cross-community bridge._
- **Should `capture/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06205673758865248 - nodes in this community are weakly interconnected._