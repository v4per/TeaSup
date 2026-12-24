# Graph Report - TeaSup  (2026-12-25)

## Corpus Check
- 67 files · ~70,025 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 9 file(s) not represented in the graph (top: .proto 4, (none) 2, .toml 2)

## Summary
- 806 nodes · 1480 edges · 37 communities (26 shown, 11 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 77 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `3d2343e8`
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
- service/src/lib.rs
- tauri.conf.json
- teasup-common
- session.rs
- limits.rs
- default.json
- createCard
- ipc/src/lib.rs
- ping.rs
- Module
- Action
- worker.rs
- IpcFrame
- settings.js
- worker/src/lib.rs
- relay
- worker/src/main.rs

## God Nodes (most connected - your core abstractions)
1. `MasterCore` - 33 edges
2. `Module` - 21 edges
3. `Identity` - 20 edges
4. `AppState` - 17 edges
5. `client_endpoint()` - 15 edges
6. `BgraFrame` - 15 edges
7. `AgentEntry` - 14 edges
8. `Action` - 14 edges
9. `Catalog` - 13 edges
10. `server_endpoint()` - 13 edges

## Surprising Connections (you probably didn't know these)
- `hello_frame_carries_session_and_token()` --calls--> `hello_frame()`  [INFERRED]
  crates/worker/tests/worker.rs → crates/worker/src/lib.rs
- `main()` --calls--> `client_endpoint()`  [INFERRED]
  crates/cli/src/main.rs → crates/transport/src/lib.rs
- `main()` --calls--> `connect()`  [INFERRED]
  crates/cli/src/main.rs → crates/transport/src/lib.rs
- `send_frame()` --calls--> `write_frame()`  [INFERRED]
  crates/ipc/src/lib.rs → crates/transport/src/lib.rs
- `start()` --calls--> `send_frame()`  [INFERRED]
  crates/service/src/monitor.rs → crates/ipc/src/lib.rs

## Import Cycles
- 1-file cycle: `crates/capture/src/lib.rs -> crates/capture/src/lib.rs`
- 2-file cycle: `crates/video/src/ffmpeg.rs -> crates/video/src/lib.rs -> crates/video/src/ffmpeg.rs`

## Communities (37 total, 11 thin omitted)

### Community 0 - "constants.rs"
Cohesion: 0.02
Nodes (85): ANNOTATE, AUTH_OK, BLOCK_APP, BLOCK_DOMAIN, BLOCK_INTERNET, BROADCAST, CANCEL, CAPTURE (+77 more)

### Community 1 - "transport/src/lib.rs"
Cohesion: 0.07
Nodes (26): TlsIdentity, allowed_masters_file_overrides_pinned_master(), quic_service_ping_roundtrip(), spawn_server(), unknown_master_key_gets_auth_denied(), algs(), authenticate(), client_endpoint() (+18 more)

### Community 2 - "capture/src/lib.rs"
Cohesion: 0.06
Nodes (8): Capturer, desktop_dxgi(), DxgiCapturer, synthetic_capture_changes_frames(), SyntheticCapturer, Options, pump(), spawn()

### Community 3 - "crypto/src/lib.rs"
Cohesion: 0.07
Nodes (15): dpapi_roundtrip(), protect(), unprotect(), hex_encode(), Identity, pkcs8_ed25519(), PublicKey, Result (+7 more)

### Community 4 - "discovery/src/lib.rs"
Cohesion: 0.10
Nodes (18): AgentAnnouncement, BROADCAST_MAGIC, BROADCAST_PORT, browse(), default_broadcast_addr(), discover_broadcast(), register(), SERVICE_TYPE (+10 more)

### Community 5 - "protocol/src/lib.rs"
Cohesion: 0.08
Nodes (20): decode_frame(), encode_frame(), FrameError, Io, TooLarge, Truncated, read_frame(), teasup_common::Error (+12 more)

### Community 7 - "master-core/src/lib.rs"
Cohesion: 0.05
Nodes (48): addresses(), mac_bytes(), macs(), normalize_mac(), validate_address(), atomic_replace(), Catalog, CatalogEntry (+40 more)

### Community 8 - "catalog.rs"
Cohesion: 0.08
Nodes (23): load_toml(), parse_toml(), Error, Config, Crypto, Internal, InvalidInput, Io (+15 more)

### Community 9 - "Error"
Cohesion: 0.14
Nodes (3): DeviceId, RequestId, SessionId

### Community 10 - "video/src/lib.rs"
Cohesion: 0.11
Nodes (15): ffmpeg_probe(), FfmpegEncoder, bgra_to_rgb(), BgraFrame, Decoder, downscale_bgra(), Encoder, jpeg_roundtrip_keeps_dimensions() (+7 more)

### Community 12 - "service/src/lib.rs"
Cohesion: 0.08
Nodes (17): master_ping_roundtrip(), Auth, decode(), denied(), dispatch(), encode(), listen(), load_identities() (+9 more)

### Community 13 - "tauri.conf.json"
Cohesion: 0.13
Nodes (14): app, security, windows, withGlobalTauri, build, frontendDist, bundle, active (+6 more)

### Community 14 - "teasup-common"
Cohesion: 0.45
Nodes (13): teasup-capture, teasup-cli, teasup-common, teasup-crypto, teasup-discovery, teasup-ipc, teasup-master, teasup-master-core (+5 more)

### Community 15 - "session.rs"
Cohesion: 0.11
Nodes (13): new_ring(), SharedRing, SLOT_ALIGN, active_sessions(), OwnedHandle, spawn_in_session(), spawn_worker(), winlogon_pid() (+5 more)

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

### Community 23 - "ping.rs"
Cohesion: 0.08
Nodes (6): flag(), flag_string(), load_or_create(), main(), usage(), desktop_monitor_roundtrip()

### Community 24 - "Module"
Cohesion: 0.12
Nodes (17): Module, Capture, Chat, Classroom, Clipboard, Demo, Desktop, Discovery (+9 more)

### Community 25 - "Action"
Cohesion: 0.20
Nodes (10): Action, Get, Info, Inject, Lock, Ping, Set, Start (+2 more)

### Community 26 - "worker.rs"
Cohesion: 0.22
Nodes (6): dispatch(), is_allowed(), allow_list_is_session_scoped(), dispatch_accepts_capture_start(), dispatch_rejects_host_module(), hello_frame_carries_session_and_token()

### Community 27 - "IpcFrame"
Cohesion: 0.33
Nodes (7): decode_ipc(), encode_ipc(), recv_frame(), recv_output(), send_frame(), ipc_frame_codec_roundtrip(), ipc_pipe_roundtrip()

### Community 28 - "settings.js"
Cohesion: 0.57
Nodes (6): addRow(), byId(), catalog, collectEntries(), load(), loadIfaces()

### Community 29 - "worker/src/lib.rs"
Cohesion: 0.33
Nodes (5): hello_frame(), invalid(), serve_stream(), WorkerConfig, worker_serve_handshake_and_request()

### Community 30 - "relay"
Cohesion: 0.25
Nodes (5): pipe_name(), pipe_name_is_session_scoped(), is_interactive(), relay(), start()

## Knowledge Gaps
- **42 isolated node(s):** `Control`, `Monitor`, `Empty`, `TooLarge`, `Get` (+37 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 331 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Error` connect `catalog.rs` to `constants.rs`, `capture/src/lib.rs`, `crypto/src/lib.rs`, `video/src/lib.rs`, `session.rs`, `worker/src/lib.rs`?**
  _High betweenness centrality (0.194) - this node is a cross-community bridge._
- **Are the 8 inferred relationships involving `client_endpoint()` (e.g. with `main()` and `.connection()`) actually correct?**
  _`client_endpoint()` has 8 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Control`, `Monitor`, `Empty` to the rest of the system?**
  _42 weakly-connected nodes found - possible missing edges._
- **Should `constants.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.023255813953488372 - nodes in this community are weakly interconnected._
- **Why does `Module` connect `Module` to `constants.rs`, `worker/src/lib.rs`, `worker.rs`, `protocol/src/lib.rs`?**
  _High betweenness centrality (0.050) - this node is a cross-community bridge._
- **Should `transport/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06873706004140787 - nodes in this community are weakly interconnected._
- **Why does `Identity` connect `crypto/src/lib.rs` to `transport/src/lib.rs`, `master-core/src/lib.rs`, `catalog.rs`, `service/src/lib.rs`, `ping.rs`?**
  _High betweenness centrality (0.043) - this node is a cross-community bridge._