# Graph Report - TeaSup  (2026-12-25)

## Corpus Check
- 69 files · ~74,991 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: .proto 5, (none) 2, .toml 2)

## Summary
- 898 nodes · 1683 edges · 47 communities (32 shown, 15 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 83 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `136c3884`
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
- session.rs
- video/src/lib.rs
- service/src/monitor.rs
- svc.rs
- tauri.conf.json
- teasup-common
- limits.rs
- default.json
- createCard
- ipc/src/lib.rs
- Module
- Action
- cli/src/main.rs
- IpcFrame
- settings.js
- control.js
- service/src/monitor.rs
- input.rs
- master/src/main.rs
- service/src/lib.rs
- cli/src/main.rs
- FrameError
- tests/codec.rs
- ProtocolError
- ping.rs

## God Nodes (most connected - your core abstractions)
1. `MasterCore` - 35 edges
2. `Module` - 24 edges
3. `AppState` - 22 edges
4. `Identity` - 20 edges
5. `Action` - 17 edges
6. `client_endpoint()` - 16 edges
7. `AgentEntry` - 15 edges
8. `BgraFrame` - 15 edges
9. `serve_connection()` - 14 edges
10. `DxgiCapturer` - 13 edges

## Surprising Connections (you probably didn't know these)
- `connect_agent()` --calls--> `client_endpoint()`  [INFERRED]
  crates/cli/src/main.rs → crates/transport/src/lib.rs
- `connect_agent()` --calls--> `connect()`  [INFERRED]
  crates/cli/src/main.rs → crates/transport/src/lib.rs
- `master_ping_roundtrip()` --calls--> `server_endpoint()`  [INFERRED]
  crates/master-core/tests/master.rs → crates/transport/src/lib.rs
- `spawn_server()` --calls--> `load_identities()`  [INFERRED]
  crates/service/tests/ping.rs → crates/service/src/lib.rs
- `dispatch_ping_returns_pong()` --calls--> `dispatch()`  [INFERRED]
  crates/service/tests/ping.rs → crates/service/src/lib.rs

## Import Cycles
- 1-file cycle: `crates/capture/src/lib.rs -> crates/capture/src/lib.rs`
- 2-file cycle: `crates/video/src/ffmpeg.rs -> crates/video/src/lib.rs -> crates/video/src/ffmpeg.rs`

## Communities (47 total, 15 thin omitted)

### Community 0 - "constants.rs"
Cohesion: 0.02
Nodes (85): ANNOTATE, AUTH_OK, BLOCK_APP, BLOCK_DOMAIN, BLOCK_INTERNET, BROADCAST, CANCEL, CAPTURE (+77 more)

### Community 1 - "transport/src/lib.rs"
Cohesion: 0.08
Nodes (18): algs(), authenticate(), echo_client(), echo_server_stream(), err(), key_der(), PinnedClientVerifier, PinnedServerVerifier (+10 more)

### Community 2 - "capture/src/lib.rs"
Cohesion: 0.06
Nodes (10): Capturer, desktop_dxgi(), DxgiCapturer, every_monitor_is_capturable(), monitor_list_is_consistent(), MonitorInfo, monitors(), outputs() (+2 more)

### Community 3 - "crypto/src/lib.rs"
Cohesion: 0.07
Nodes (16): dpapi_roundtrip(), protect(), unprotect(), Error, hex_encode(), Identity, pkcs8_ed25519(), PublicKey (+8 more)

### Community 4 - "discovery/src/lib.rs"
Cohesion: 0.07
Nodes (15): DeviceId, RequestId, SessionId, AgentAnnouncement, BROADCAST_MAGIC, BROADCAST_PORT, browse(), default_broadcast_addr() (+7 more)

### Community 5 - "protocol/src/lib.rs"
Cohesion: 0.27
Nodes (4): event(), request(), response(), envelope_roundtrip()

### Community 7 - "master-core/src/lib.rs"
Cohesion: 0.06
Nodes (35): TlsIdentity, default_catalog_path(), AgentEntry, CatalogEntry, Control, ControlInput, Key, MouseButton (+27 more)

### Community 8 - "catalog.rs"
Cohesion: 0.06
Nodes (39): load_toml(), parse_toml(), Error, Config, Crypto, Internal, InvalidInput, Io (+31 more)

### Community 9 - "session.rs"
Cohesion: 0.11
Nodes (12): new_ring(), SharedRing, SLOT_ALIGN, OwnedHandle, spawn_in_session(), spawn_worker(), winlogon_pid(), winlogon_pid_is_session_scoped() (+4 more)

### Community 10 - "video/src/lib.rs"
Cohesion: 0.06
Nodes (23): ffmpeg_probe(), FfmpegEncoder, bgra_to_rgb(), BgraFrame, Decoder, downscale_bgra(), Encoder, jpeg_roundtrip_keeps_dimensions() (+15 more)

### Community 11 - "service/src/monitor.rs"
Cohesion: 0.15
Nodes (6): Active, active_slot(), ActiveGuard, clear_active(), set_active(), SLOT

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

### Community 24 - "Module"
Cohesion: 0.12
Nodes (17): Module, Capture, Chat, Classroom, Clipboard, Demo, Desktop, Discovery (+9 more)

### Community 25 - "Action"
Cohesion: 0.20
Nodes (10): Action, Get, Info, Inject, Lock, Ping, Set, Start (+2 more)

### Community 26 - "cli/src/main.rs"
Cohesion: 0.12
Nodes (14): dispatch(), hello_frame(), invalid(), is_allowed(), read_token_from_stdin(), serve_stream(), WorkerConfig, main() (+6 more)

### Community 27 - "IpcFrame"
Cohesion: 0.27
Nodes (8): decode_ipc(), encode_ipc(), recv_frame(), recv_output(), send_frame(), ipc_frame_codec_roundtrip(), ipc_pipe_roundtrip(), read_frame()

### Community 28 - "settings.js"
Cohesion: 0.57
Nodes (6): addRow(), byId(), catalog, collectEntries(), load(), loadIfaces()

### Community 29 - "control.js"
Cohesion: 0.22
Nodes (13): byId(), ctx, flushMoves(), KEYMAP, queueMove(), releaseKeys(), screen, sendInputFor() (+5 more)

### Community 30 - "service/src/monitor.rs"
Cohesion: 0.29
Nodes (6): call(), error_response(), is_interactive(), relay(), request(), start()

### Community 31 - "input.rs"
Cohesion: 0.24
Nodes (6): decode(), decodes_events_and_rejects_empty(), inject(), maps_events_to_send_input_flags(), roundtrip(), to_input()

### Community 32 - "master/src/main.rs"
Cohesion: 0.13
Nodes (23): ConnectionSettings, PingResult, add_agent(), apply_catalog(), AppState, control(), control_input(), ControlSlot (+15 more)

### Community 33 - "service/src/lib.rs"
Cohesion: 0.19
Nodes (13): master_ping_roundtrip(), Auth, decode(), denied(), dispatch(), encode(), listen(), load_identities() (+5 more)

### Community 35 - "cli/src/main.rs"
Cohesion: 0.36
Nodes (9): connect_agent(), flag(), flag_num(), flag_string(), load_or_create(), main(), request(), response_payload() (+1 more)

### Community 37 - "FrameError"
Cohesion: 0.15
Nodes (7): FrameError, Io, TooLarge, Truncated, read_frame(), teasup_common::Error, write_frame()

### Community 39 - "tests/codec.rs"
Cohesion: 0.48
Nodes (5): decode_frame(), encode_frame(), frame_rejects_oversized(), frame_roundtrip(), frame_truncated()

### Community 40 - "ProtocolError"
Cohesion: 0.50
Nodes (4): Error, ProtocolError, Empty, TooLarge

## Knowledge Gaps
- **44 isolated node(s):** `Monitor`, `Control`, `Control`, `Monitor`, `Capture` (+39 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 351 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **15 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Error` connect `crypto/src/lib.rs` to `catalog.rs`, `session.rs`, `video/src/lib.rs`, `constants.rs`?**
  _High betweenness centrality (0.092) - this node is a cross-community bridge._
- **What connects `Monitor`, `Control`, `Control` to the rest of the system?**
  _44 weakly-connected nodes found - possible missing edges._
- **Should `constants.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.023255813953488372 - nodes in this community are weakly interconnected._
- **Why does `Module` connect `Module` to `constants.rs`, `service/src/lib.rs`, `cli/src/main.rs`, `protocol/src/lib.rs`, `tests/codec.rs`, `master-core/src/lib.rs`, `ping.rs`, `cli/src/main.rs`?**
  _High betweenness centrality (0.085) - this node is a cross-community bridge._
- **Should `transport/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07581453634085213 - nodes in this community are weakly interconnected._
- **Why does `Action` connect `Action` to `constants.rs`, `service/src/lib.rs`, `cli/src/main.rs`, `protocol/src/lib.rs`, `tests/codec.rs`, `master-core/src/lib.rs`, `ping.rs`, `cli/src/main.rs`?**
  _High betweenness centrality (0.071) - this node is a cross-community bridge._
- **Should `capture/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06205673758865248 - nodes in this community are weakly interconnected._