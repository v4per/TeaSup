# Graph Report - TeaSup  (2026-12-25)

## Corpus Check
- 67 files · ~71,395 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 9 file(s) not represented in the graph (top: .proto 4, (none) 2, .toml 2)

## Summary
- 828 nodes · 1517 edges · 48 communities (30 shown, 18 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 79 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `82f66a3d`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- constants.rs
- transport/src/lib.rs
- capture/src/lib.rs
- crypto/src/lib.rs
- discovery/src/lib.rs
- protocol/src/lib.rs
- service/src/monitor.rs
- master-core/src/lib.rs
- catalog.rs
- Error
- video/src/lib.rs
- svc.rs
- tauri.conf.json
- teasup-common
- master.rs
- limits.rs
- default.json
- createCard
- ipc/src/lib.rs
- worker/src/monitor.rs
- Module
- Action
- cli/src/main.rs
- IpcFrame
- settings.js
- DxgiCapturer
- service/src/monitor.rs
- Capturer
- service/src/lib.rs
- src/codec.rs
- FrameError
- tests/codec.rs
- ProtocolError
- ServiceConfig

## God Nodes (most connected - your core abstractions)
1. `MasterCore` - 33 edges
2. `Identity` - 20 edges
3. `Module` - 19 edges
4. `AppState` - 17 edges
5. `BgraFrame` - 15 edges
6. `client_endpoint()` - 15 edges
7. `DxgiCapturer` - 14 edges
8. `AgentEntry` - 14 edges
9. `Catalog` - 13 edges
10. `server_endpoint()` - 13 edges

## Surprising Connections (you probably didn't know these)
- `spawn_server()` --calls--> `load_identities()`  [INFERRED]
  crates/service/tests/ping.rs → crates/service/src/lib.rs
- `dispatch_ping_returns_pong()` --calls--> `dispatch()`  [INFERRED]
  crates/service/tests/ping.rs → crates/service/src/lib.rs
- `relay()` --calls--> `encode()`  [INFERRED]
  crates/service/src/monitor.rs → crates/service/src/lib.rs
- `spawn_server()` --calls--> `serve_connection()`  [INFERRED]
  crates/service/tests/ping.rs → crates/service/src/lib.rs
- `listen()` --calls--> `server_endpoint()`  [INFERRED]
  crates/service/src/lib.rs → crates/transport/src/lib.rs

## Import Cycles
- 1-file cycle: `crates/capture/src/lib.rs -> crates/capture/src/lib.rs`
- 2-file cycle: `crates/video/src/ffmpeg.rs -> crates/video/src/lib.rs -> crates/video/src/ffmpeg.rs`

## Communities (48 total, 18 thin omitted)

### Community 0 - "constants.rs"
Cohesion: 0.02
Nodes (85): ANNOTATE, AUTH_OK, BLOCK_APP, BLOCK_DOMAIN, BLOCK_INTERNET, BROADCAST, CANCEL, CAPTURE (+77 more)

### Community 1 - "transport/src/lib.rs"
Cohesion: 0.07
Nodes (26): TlsIdentity, allowed_masters_file_overrides_pinned_master(), dispatch_ping_returns_pong(), quic_service_ping_roundtrip(), spawn_server(), unknown_master_key_gets_auth_denied(), algs(), authenticate() (+18 more)

### Community 2 - "capture/src/lib.rs"
Cohesion: 0.09
Nodes (4): monitor_list_is_consistent(), MonitorInfo, monitors(), outputs()

### Community 3 - "crypto/src/lib.rs"
Cohesion: 0.05
Nodes (19): dpapi_roundtrip(), protect(), unprotect(), Error, hex_encode(), Identity, pkcs8_ed25519(), PublicKey (+11 more)

### Community 4 - "discovery/src/lib.rs"
Cohesion: 0.11
Nodes (18): AgentAnnouncement, BROADCAST_MAGIC, BROADCAST_PORT, browse(), default_broadcast_addr(), discover_broadcast(), register(), SERVICE_TYPE (+10 more)

### Community 5 - "protocol/src/lib.rs"
Cohesion: 0.21
Nodes (4): event(), request(), response(), envelope_roundtrip()

### Community 7 - "master-core/src/lib.rs"
Cohesion: 0.05
Nodes (48): addresses(), mac_bytes(), macs(), normalize_mac(), validate_address(), atomic_replace(), Catalog, CatalogEntry (+40 more)

### Community 8 - "catalog.rs"
Cohesion: 0.06
Nodes (31): load_toml(), parse_toml(), Error, Config, Crypto, Internal, InvalidInput, Io (+23 more)

### Community 9 - "Error"
Cohesion: 0.15
Nodes (3): DeviceId, RequestId, SessionId

### Community 10 - "video/src/lib.rs"
Cohesion: 0.10
Nodes (15): ffmpeg_probe(), FfmpegEncoder, bgra_to_rgb(), BgraFrame, Decoder, downscale_bgra(), Encoder, jpeg_roundtrip_keeps_dimensions() (+7 more)

### Community 12 - "svc.rs"
Cohesion: 0.13
Nodes (4): run_service(), service_main(), SERVICE_NAME, SERVICE_TYPE

### Community 13 - "tauri.conf.json"
Cohesion: 0.13
Nodes (14): app, security, windows, withGlobalTauri, build, frontendDist, bundle, active (+6 more)

### Community 14 - "teasup-common"
Cohesion: 0.45
Nodes (13): teasup-capture, teasup-cli, teasup-common, teasup-crypto, teasup-discovery, teasup-ipc, teasup-master, teasup-master-core (+5 more)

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

### Community 23 - "worker/src/monitor.rs"
Cohesion: 0.19
Nodes (4): Options, parses_optional_monitor(), pump(), spawn()

### Community 24 - "Module"
Cohesion: 0.12
Nodes (17): Module, Capture, Chat, Classroom, Clipboard, Demo, Desktop, Discovery (+9 more)

### Community 25 - "Action"
Cohesion: 0.20
Nodes (10): Action, Get, Info, Inject, Lock, Ping, Set, Start (+2 more)

### Community 26 - "cli/src/main.rs"
Cohesion: 0.08
Nodes (23): connect_agent(), flag(), flag_num(), flag_string(), load_or_create(), main(), request(), response_payload() (+15 more)

### Community 27 - "IpcFrame"
Cohesion: 0.27
Nodes (8): decode_ipc(), encode_ipc(), recv_frame(), recv_output(), send_frame(), ipc_frame_codec_roundtrip(), ipc_pipe_roundtrip(), read_frame()

### Community 28 - "settings.js"
Cohesion: 0.57
Nodes (6): addRow(), byId(), catalog, collectEntries(), load(), loadIfaces()

### Community 30 - "service/src/monitor.rs"
Cohesion: 0.21
Nodes (5): call(), is_interactive(), relay(), SLOT, start()

### Community 31 - "Capturer"
Cohesion: 0.25
Nodes (4): Capturer, desktop_dxgi(), synthetic_capture_changes_frames(), SyntheticCapturer

### Community 33 - "service/src/lib.rs"
Cohesion: 0.24
Nodes (8): master_ping_roundtrip(), Auth, decode(), denied(), dispatch(), encode(), load_identities(), serve_connection()

### Community 38 - "FrameError"
Cohesion: 0.29
Nodes (6): FrameError, Io, TooLarge, Truncated, teasup_common::Error, write_frame()

### Community 39 - "tests/codec.rs"
Cohesion: 0.60
Nodes (5): decode_frame(), encode_frame(), frame_rejects_oversized(), frame_roundtrip(), frame_truncated()

### Community 40 - "ProtocolError"
Cohesion: 0.50
Nodes (4): Error, ProtocolError, Empty, TooLarge

### Community 41 - "ServiceConfig"
Cohesion: 0.29
Nodes (5): listen(), run(), run_interactive(), ServiceConfig, main()

## Knowledge Gaps
- **42 isolated node(s):** `Control`, `Monitor`, `Capture`, `Chat`, `Classroom` (+37 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 335 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Error` connect `crypto/src/lib.rs` to `catalog.rs`, `constants.rs`, `video/src/lib.rs`?**
  _High betweenness centrality (0.186) - this node is a cross-community bridge._
- **What connects `Control`, `Monitor`, `Capture` to the rest of the system?**
  _42 weakly-connected nodes found - possible missing edges._
- **Should `constants.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.023255813953488372 - nodes in this community are weakly interconnected._
- **Why does `Module` connect `Module` to `constants.rs`, `protocol/src/lib.rs`, `tests/codec.rs`?**
  _High betweenness centrality (0.043) - this node is a cross-community bridge._
- **Should `transport/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06947996589940324 - nodes in this community are weakly interconnected._
- **Why does `Identity` connect `crypto/src/lib.rs` to `service/src/lib.rs`, `cli/src/main.rs`, `transport/src/lib.rs`, `master-core/src/lib.rs`?**
  _High betweenness centrality (0.042) - this node is a cross-community bridge._
- **Should `capture/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09230769230769231 - nodes in this community are weakly interconnected._