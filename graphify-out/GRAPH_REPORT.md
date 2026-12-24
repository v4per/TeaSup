# Graph Report - TeaSup  (2026-12-24)

## Corpus Check
- 59 files · ~59,772 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 9 file(s) not represented in the graph (top: .proto 4, (none) 2, .toml 2)

## Summary
- 654 nodes · 1155 edges · 24 communities (21 shown, 3 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 55 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `ed602d27`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- constants.rs
- transport/src/lib.rs
- capture/src/lib.rs
- crypto/src/lib.rs
- service/src/lib.rs
- protocol/src/lib.rs
- ipc/src/lib.rs
- master-core/src/lib.rs
- Module
- Error
- video/src/lib.rs
- discovery/src/lib.rs
- svc.rs
- tauri.conf.json
- teasup-common
- SharedRing
- limits.rs
- default.json
- createCard
- ProtocolError
- worker/src/lib.rs

## God Nodes (most connected - your core abstractions)
1. `Module` - 25 edges
2. `MasterCore` - 20 edges
3. `Identity` - 19 edges
4. `Action` - 18 edges
5. `BgraFrame` - 15 edges
6. `Result` - 15 edges
7. `DxgiCapturer` - 13 edges
8. `client_endpoint()` - 13 edges
9. `server_endpoint()` - 13 edges
10. `FrameError` - 12 edges

## Surprising Connections (you probably didn't know these)
- `hello_frame_carries_session_and_token()` --calls--> `hello_frame()`  [INFERRED]
  crates/worker/tests/worker.rs → crates/worker/src/lib.rs
- `quic_service_ping_roundtrip()` --calls--> `load_identities()`  [INFERRED]
  crates/service/tests/ping.rs → crates/service/src/lib.rs
- `quic_service_ping_roundtrip()` --calls--> `serve_connection()`  [INFERRED]
  crates/service/tests/ping.rs → crates/service/src/lib.rs
- `main()` --calls--> `client_endpoint()`  [INFERRED]
  crates/cli/src/main.rs → crates/transport/src/lib.rs
- `main()` --calls--> `connect()`  [INFERRED]
  crates/cli/src/main.rs → crates/transport/src/lib.rs

## Import Cycles
- 1-file cycle: `crates/capture/src/lib.rs -> crates/capture/src/lib.rs`
- 2-file cycle: `crates/video/src/ffmpeg.rs -> crates/video/src/lib.rs -> crates/video/src/ffmpeg.rs`

## Communities (24 total, 3 thin omitted)

### Community 0 - "constants.rs"
Cohesion: 0.02
Nodes (85): ANNOTATE, AUTH_OK, BLOCK_APP, BLOCK_DOMAIN, BLOCK_INTERNET, BROADCAST, CANCEL, CAPTURE (+77 more)

### Community 1 - "transport/src/lib.rs"
Cohesion: 0.07
Nodes (22): TlsIdentity, quic_service_ping_roundtrip(), algs(), client_endpoint(), connect(), echo_client(), echo_server_stream(), err() (+14 more)

### Community 2 - "capture/src/lib.rs"
Cohesion: 0.07
Nodes (5): Capturer, desktop_dxgi(), DxgiCapturer, synthetic_capture_changes_frames(), SyntheticCapturer

### Community 3 - "crypto/src/lib.rs"
Cohesion: 0.07
Nodes (16): dpapi_roundtrip(), protect(), unprotect(), Error, hex_encode(), Identity, pkcs8_ed25519(), PublicKey (+8 more)

### Community 4 - "service/src/lib.rs"
Cohesion: 0.05
Nodes (28): flag(), flag_string(), load_or_create(), main(), usage(), master_ping_roundtrip(), Action, Get (+20 more)

### Community 5 - "protocol/src/lib.rs"
Cohesion: 0.09
Nodes (16): decode_frame(), encode_frame(), FrameError, Io, TooLarge, Truncated, read_frame(), teasup_common::Error (+8 more)

### Community 6 - "ipc/src/lib.rs"
Cohesion: 0.05
Nodes (19): accept(), connect_client(), create_server(), decode_ipc(), encode_ipc(), PIPE_FRAME_MAX, pipe_name(), recv_frame() (+11 more)

### Community 7 - "master-core/src/lib.rs"
Cohesion: 0.10
Nodes (20): AgentEntry, decode_media(), discover_agents(), encode_media(), MasterCore, Monitor, parse_addr(), PingResult (+12 more)

### Community 8 - "Module"
Cohesion: 0.12
Nodes (17): Module, Capture, Chat, Classroom, Clipboard, Demo, Desktop, Discovery (+9 more)

### Community 9 - "Error"
Cohesion: 0.07
Nodes (17): load_toml(), parse_toml(), Error, Config, Crypto, Internal, InvalidInput, Io (+9 more)

### Community 10 - "video/src/lib.rs"
Cohesion: 0.14
Nodes (15): ffmpeg_probe(), FfmpegEncoder, bgra_to_rgb(), BgraFrame, Decoder, downscale_bgra(), Encoder, jpeg_roundtrip_keeps_dimensions() (+7 more)

### Community 11 - "discovery/src/lib.rs"
Cohesion: 0.19
Nodes (9): AgentAnnouncement, BROADCAST_MAGIC, BROADCAST_PORT, browse(), default_broadcast_addr(), discover_broadcast(), register(), SERVICE_TYPE (+1 more)

### Community 12 - "svc.rs"
Cohesion: 0.13
Nodes (4): run_service(), service_main(), SERVICE_NAME, SERVICE_TYPE

### Community 13 - "tauri.conf.json"
Cohesion: 0.13
Nodes (14): app, security, windows, withGlobalTauri, build, frontendDist, bundle, active (+6 more)

### Community 14 - "teasup-common"
Cohesion: 0.44
Nodes (13): teasup-capture, teasup-cli, teasup-common, teasup-crypto, teasup-discovery, teasup-ipc, teasup-master, teasup-master-core (+5 more)

### Community 15 - "SharedRing"
Cohesion: 0.20
Nodes (3): new_ring(), SharedRing, SLOT_ALIGN

### Community 16 - "limits.rs"
Cohesion: 0.29
Nodes (6): CLIPBOARD_MAX, CONTROL_MAX, FILE_CHUNK, MAX_STREAMS, MEDIA_MAX, PROTOCOL_VERSION

### Community 17 - "default.json"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 18 - "createCard"
Cohesion: 0.47
Nodes (3): byId(), createCard(), refresh()

### Community 19 - "ProtocolError"
Cohesion: 0.50
Nodes (4): Error, ProtocolError, Empty, TooLarge

### Community 23 - "worker/src/lib.rs"
Cohesion: 0.19
Nodes (12): dispatch(), hello_frame(), invalid(), is_allowed(), read_token_from_stdin(), serve_stream(), WorkerConfig, main() (+4 more)

## Knowledge Gaps
- **43 isolated node(s):** `Control`, `Monitor`, `teasup-discovery`, `Empty`, `TooLarge` (+38 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 286 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **3 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Error` connect `crypto/src/lib.rs` to `constants.rs`, `transport/src/lib.rs`, `service/src/lib.rs`, `ipc/src/lib.rs`, `master-core/src/lib.rs`, `Error`, `video/src/lib.rs`, `SharedRing`, `worker/src/lib.rs`?**
  _High betweenness centrality (0.269) - this node is a cross-community bridge._
- **What connects `Control`, `Monitor`, `teasup-discovery` to the rest of the system?**
  _43 weakly-connected nodes found - possible missing edges._
- **Should `constants.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.023255813953488372 - nodes in this community are weakly interconnected._
- **Why does `Module` connect `Module` to `constants.rs`, `service/src/lib.rs`, `protocol/src/lib.rs`, `master-core/src/lib.rs`, `worker/src/lib.rs`?**
  _High betweenness centrality (0.098) - this node is a cross-community bridge._
- **Should `transport/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0742447516641065 - nodes in this community are weakly interconnected._
- **Why does `Result` connect `crypto/src/lib.rs` to `transport/src/lib.rs`, `service/src/lib.rs`, `ipc/src/lib.rs`, `master-core/src/lib.rs`, `video/src/lib.rs`, `SharedRing`, `worker/src/lib.rs`?**
  _High betweenness centrality (0.090) - this node is a cross-community bridge._
- **Should `capture/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06666666666666667 - nodes in this community are weakly interconnected._