# Graph Report - TeaSup  (2026-12-26)

## Corpus Check
- 88 files · ~113,986 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 16 file(s) not represented in the graph (top: .proto 9, (none) 2, .toml 2)

## Summary
- 2566 nodes · 5339 edges · 176 communities (124 shown, 52 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 197 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `c61b27f5`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- constants.rs
- transport/src/lib.rs
- capture/src/lib.rs
- crypto/src/lib.rs
- discovery/src/lib.rs
- traffic.rs
- MasterCore
- SocketAddr
- service/src/monitor.rs
- session.rs
- video/src/lib.rs
- network_recovery.rs
- error.rs
- tauri.conf.json
- teasup-common
- limits.rs
- default.json
- main.js
- ipc/src/lib.rs
- constructor
- server_endpoint
- secure_recovery_dir.rs
- dpapi.rs
- network.rs
- settings.js
- control.js
- catalog.rs
- DeviceId
- master/src/main.rs
- ControlInput
- worker/src/files.rs
- cli/src/main.rs
- reconcile.rs
- worker/src/lib.rs
- _register
- ProtocolError
- handleMouseDown
- terminal.rs
- FrameError
- r
- svc.rs
- algs
- a
- _getCyclicIndex
- update
- _eraseAttrData
- worker/src/monitor.rs
- error.rs
- _identifier
- ffmpeg.rs
- ping.rs
- wol.rs
- IpcFrame
- path
- _handleOptionsChanged
- ServiceConfig
- lock.rs
- auth.rs
- DxgiCapturer
- render
- delete
- _setCursor
- terminal.js
- ns
- SharedRing
- SyntheticCapturer
- ._handlerFb
- Module
- _moveCursor
- service/src/files.rs
- _createAccessibilityTreeNode
- tests/files.rs
- _log
- s
- i
- resolve.rs
- _onPointerDown
- vi
- charAttributes
- t
- master.rs
- _refreshDecorations
- input.rs
- addDecoration
- registerLink
- wcwidth
- protocol/src/lib.rs
- _refreshComputedValues
- _setDprAndFireIfDiffers
- _setOrReportSpecialColor
- Gn
- areSelectionValuesReversed
- Lt
- _getJoinedRanges
- getSameOriginWindowChain
- _handleLinkHover
- _is
- _sanitizeAndValidateOption
- addMarker
- _applyScrollModifier
- check
- updateCompositionElements
- _equalEvents
- getFgColor
- getFgColorMode
- hasExtendedAttrs
- ie
- isFgDefault
- isFgPalette
- isFgRGB
- measure
- Vo
- restoreColor
- service/src/lib.rs
- _handleMouseUp
- onTouchEnd
- createRow
- scrollLeft
- plan_rules
- dispatch
- e
- i
- message
- master-core/src/lib.rs
- Host
- DnsShared
- .update
- resize
- Ke
- o
- n
- _initGlobal
- onmouseleave
- O
- connections
- _initAnimation
- _checkProposedApi
- getWindowId
- Ci
- _updateShouldBeVisible
- _handleMouseMove
- _performSmoothScrolling
- domain_map
- reset
- rows

## God Nodes (most connected - your core abstractions)
1. `constructor()` - 187 edges
2. `MasterCore` - 42 edges
3. `t()` - 40 edges
4. `e()` - 38 edges
5. `AppState` - 38 edges
6. `Host` - 25 edges
7. `i()` - 24 edges
8. `refresh()` - 23 edges
9. `Module` - 22 edges
10. `Identity` - 21 edges

## Surprising Connections (you probably didn't know these)
- `distribute_file_sends_checked_frames_over_quic()` --calls--> `server_endpoint()`  [INFERRED]
  crates/master-core/tests/master.rs → crates/transport/src/lib.rs
- `serve()` --calls--> `response()`  [INFERRED]
  crates/service/src/files.rs → crates/protocol/src/lib.rs
- `hello_frame_carries_session_and_token()` --calls--> `hello_frame()`  [INFERRED]
  crates/worker/tests/worker.rs → crates/worker/src/lib.rs
- `serve()` --references--> `WorkerConfig`  [INFERRED]
  crates/worker/src/files.rs → crates/worker/src/lib.rs
- `serve_at_root()` --references--> `WorkerConfig`  [INFERRED]
  crates/worker/src/files.rs → crates/worker/src/lib.rs

## Import Cycles
- 1-file cycle: `crates/capture/src/lib.rs -> crates/capture/src/lib.rs`
- 2-file cycle: `crates/video/src/ffmpeg.rs -> crates/video/src/lib.rs -> crates/video/src/ffmpeg.rs`

## Communities (176 total, 52 thin omitted)

### Community 0 - "constants.rs"
Cohesion: 0.02
Nodes (86): ANNOTATE, ATTACH, AUTH_OK, BLOCK_APP, BLOCK_DOMAIN, BLOCK_INTERNET, BROADCAST, CANCEL (+78 more)

### Community 1 - "transport/src/lib.rs"
Cohesion: 0.13
Nodes (14): connect(), echo_client(), echo_server_stream(), err(), key_der(), provider(), read_frame(), recv_media_once() (+6 more)

### Community 2 - "capture/src/lib.rs"
Cohesion: 0.09
Nodes (4): monitor_list_is_consistent(), MonitorInfo, monitors(), outputs()

### Community 3 - "crypto/src/lib.rs"
Cohesion: 0.13
Nodes (9): hex_encode(), Identity, pkcs8_ed25519(), PublicKey, Result, seed_roundtrip(), sign_verify_roundtrip(), tls_identity_generated() (+1 more)

### Community 4 - "discovery/src/lib.rs"
Cohesion: 0.14
Nodes (12): AgentAnnouncement, BROADCAST_MAGIC, BROADCAST_PORT, browse(), default_broadcast_addr(), discover_broadcast(), register(), SERVICE_TYPE (+4 more)

### Community 5 - "traffic.rs"
Cohesion: 0.06
Nodes (8): DEFAULT_TOP_N, MAX_DOMAINS, MAX_HISTORY, MAX_INTERVAL_MS, MAX_TOP_N, MIN_INTERVAL_MS, TCP_ESTABLISHED, TCP_LISTEN

### Community 6 - "MasterCore"
Cohesion: 0.15
Nodes (7): default_catalog_path(), AgentEntry, CatalogEntry, discover_agents(), MasterCore, PingResult, WolResult

### Community 7 - "SocketAddr"
Cohesion: 0.14
Nodes (6): accept_terminal(), lock_input(), Monitor, parse_addr(), TerminalSession, parse_addr_works()

### Community 8 - "service/src/monitor.rs"
Cohesion: 0.13
Nodes (14): FILE_SLOT, Active, active_slot(), ActiveGuard, call(), clear_active(), error_response(), is_interactive() (+6 more)

### Community 9 - "session.rs"
Cohesion: 0.20
Nodes (12): OwnedHandle, spawn_in_session(), spawn_with_primary(), spawn_worker(), start_user_helper(), UserWorkerToken, winlogon_pid(), winlogon_pid_is_session_scoped() (+4 more)

### Community 10 - "video/src/lib.rs"
Cohesion: 0.21
Nodes (9): bgra_to_rgb(), BgraFrame, Decoder, downscale_bgra(), jpeg_roundtrip_keeps_dimensions(), JpegDecoder, JpegEncoder, monitor_profile_downscales() (+1 more)

### Community 11 - "network_recovery.rs"
Cohesion: 0.06
Nodes (36): AdapterDns, completed_journal_cannot_be_replayed(), DnsConfiguration, Automatic, Static, ensure_rules_absent(), failed_guarded_recovery_keeps_pending_generation(), failed_restore_preserves_journal_and_retries_every_entry() (+28 more)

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

### Community 18 - "main.js"
Cohesion: 0.18
Nodes (16): attachDomainButton(), byId(), createCard(), execDialog, execStatus, fmtBytes(), loadTraffic(), refresh() (+8 more)

### Community 19 - "ipc/src/lib.rs"
Cohesion: 0.10
Nodes (10): accept(), client_pid(), connect_client(), create_server(), create_server_for_user(), create_server_with_sid(), current_user_sid(), PIPE_FILE_FRAME_MAX (+2 more)

### Community 23 - "constructor"
Cohesion: 0.03
Nodes (66): addEncoding(), addProtocol(), _afterResize(), _arrowPointerDown(), bell(), ca(), carriageReturn(), _checkReadonlyOptions() (+58 more)

### Community 24 - "server_endpoint"
Cohesion: 0.22
Nodes (4): TlsIdentity, tls_identity(), file_frames_roundtrip_over_pinned_quic(), wrong_pinned_cert_is_rejected()

### Community 25 - "secure_recovery_dir.rs"
Cohesion: 0.07
Nodes (12): recover_after_failure(), descriptor_string(), FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, lifecycle_lock_excludes_other_owner_until_released(), lock_lifecycle_at(), READ_CONTROL, REPARSE_POINT (+4 more)

### Community 26 - "dpapi.rs"
Cohesion: 0.16
Nodes (7): dpapi_roundtrip(), protect(), unprotect(), Error, load_or_create_identity(), load_seed(), save_seed()

### Community 27 - "network.rs"
Cohesion: 0.05
Nodes (28): a_records(), Adapter, adapters(), CLSID_POLICY, CLSID_RULE, DISCOVERY_PORT, dns_block_excludes_loopback_and_upstream(), dns_block_remote() (+20 more)

### Community 28 - "settings.js"
Cohesion: 0.57
Nodes (6): addRow(), byId(), catalog, collectEntries(), load(), loadIfaces()

### Community 29 - "control.js"
Cohesion: 0.18
Nodes (18): byId(), ctx, flushMoves(), KEYMAP, lockInput(), lockLabel(), lockStateEl, queueMove() (+10 more)

### Community 30 - "catalog.rs"
Cohesion: 0.19
Nodes (13): atomic_replace(), Catalog, CatalogEntry, ConnectionSettings, DEFAULT_PORT, default_port(), default_timeout(), entry() (+5 more)

### Community 32 - "master/src/main.rs"
Cohesion: 0.09
Nodes (46): ExecRow, add_agent(), agent_addr(), apply_catalog(), AppState, control(), control_input(), ControlSlot (+38 more)

### Community 33 - "ControlInput"
Cohesion: 0.46
Nodes (6): ControlInput, Key, MouseButton, MouseMove, Wheel, send_input()

### Community 34 - "worker/src/files.rs"
Cohesion: 0.11
Nodes (17): BACKUP_SEMANTICS, DELETE_ON_CLOSE, documents_directory(), file_frames_reach_user_helper_through_quic_and_ipc(), GENERIC_WRITE_AND_DELETE, helper_accepts_verified_file_through_ipc(), invalid(), lock_root() (+9 more)

### Community 35 - "cli/src/main.rs"
Cohesion: 0.25
Nodes (11): connect_agent(), flag(), flag_num(), flag_string(), load_or_create(), main(), print_traffic(), request() (+3 more)

### Community 37 - "reconcile.rs"
Cohesion: 0.15
Nodes (9): clear_state(), Held, invalid_state_file_means_unlocked(), lock_without_session_keeps_state_and_reports_pending(), persisted_lock_is_restored_as_pending(), read_state(), Reconcile, state_dir() (+1 more)

### Community 38 - "worker/src/lib.rs"
Cohesion: 0.11
Nodes (11): dispatch(), hello_frame(), invalid(), is_allowed(), read_token_from_stdin(), serve_stream(), WorkerConfig, main() (+3 more)

### Community 39 - "_register"
Cohesion: 0.17
Nodes (13): buffer(), _createArrow(), _createSlider(), onblur(), onchange(), onclick(), onfocus(), oninput() (+5 more)

### Community 40 - "ProtocolError"
Cohesion: 0.50
Nodes (4): Error, ProtocolError, Empty, TooLarge

### Community 41 - "handleMouseDown"
Cohesion: 0.14
Nodes (18): _addMouseDownListeners(), _areCoordsInSelection(), _dragScroll(), _getMouseBufferCoords(), _handleDoubleClick(), _handleIncrementalClick(), handleMouseDown(), _handleSingleClick() (+10 more)

### Community 45 - "terminal.rs"
Cohesion: 0.07
Nodes (56): hash_script(), Attach, attach(), close(), connect_stream(), conpty_shell_roundtrip(), create_shell(), DEFAULT_COLS (+48 more)

### Community 46 - "FrameError"
Cohesion: 0.14
Nodes (12): decode_frame(), encode_frame(), FrameError, Io, TooLarge, Truncated, read_frame(), teasup_common::Error (+4 more)

### Community 47 - "r"
Cohesion: 0.15
Nodes (14): fit(), proposeDimensions(), c(), d(), fr(), h(), k(), Kn() (+6 more)

### Community 48 - "svc.rs"
Cohesion: 0.14
Nodes (4): run_service(), service_main(), SERVICE_NAME, SERVICE_TYPE

### Community 49 - "algs"
Cohesion: 0.15
Nodes (3): algs(), PinnedClientVerifier, PinnedServerVerifier

### Community 50 - "a"
Cohesion: 0.42
Nodes (11): a(), el(), Fi(), Ga(), gt(), Jo(), Ni(), qa() (+3 more)

### Community 51 - "_getCyclicIndex"
Cohesion: 0.06
Nodes (38): addCodepointToCell(), Ce(), _createHyperlink(), deleteCells(), fill(), _finishHyperlink(), get(), getAsCharData() (+30 more)

### Community 52 - "update"
Cohesion: 0.18
Nodes (12): Ao(), digest(), Ia(), is(), ko(), Lo(), _push(), rs() (+4 more)

### Community 53 - "_eraseAttrData"
Cohesion: 0.15
Nodes (20): backspace(), deleteChars(), deleteColumns(), deleteLines(), _eraseAttrData(), eraseChars(), _eraseInBufferLine(), eraseInDisplay() (+12 more)

### Community 54 - "worker/src/monitor.rs"
Cohesion: 0.21
Nodes (8): control_pump_emits_frames(), Mode, Control, Monitor, Options, parses_optional_monitor(), pump(), spawn()

### Community 55 - "error.rs"
Cohesion: 0.18
Nodes (11): Error, Config, Crypto, Internal, InvalidInput, Io, Ipc, Protocol (+3 more)

### Community 56 - "_identifier"
Cohesion: 0.12
Nodes (16): addCsiHandler(), addDcsHandler(), addEscHandler(), bl(), Bs(), clearCsiHandler(), clearDcsHandler(), clearEscHandler() (+8 more)

### Community 57 - "ffmpeg.rs"
Cohesion: 0.17
Nodes (6): ffmpeg_probe(), FfmpegEncoder, Encoder, Profile, Control, Monitor

### Community 58 - "ping.rs"
Cohesion: 0.19
Nodes (12): allowed_masters_file_overrides_pinned_master(), file_distribution_requires_privileged_master(), input_ask(), network_mutation_is_disabled_for_privileged_master(), quic_service_ping_roundtrip(), spawn_server(), terminal_requires_privileged_master(), traffic_requires_privileged_master() (+4 more)

### Community 59 - "wol.rs"
Cohesion: 0.36
Nodes (7): select_broadcast(), InterfaceInfo, list_interfaces(), magic_packet(), packet_layout(), send_magic_packet(), list_interfaces()

### Community 60 - "IpcFrame"
Cohesion: 0.11
Nodes (12): decode_ipc(), encode_ipc(), pipe_name(), recv_file(), recv_frame(), recv_output(), send_frame(), validate_file_frame() (+4 more)

### Community 61 - "path"
Cohesion: 0.29
Nodes (3): load_toml(), parse_toml(), Result

### Community 62 - "_handleOptionsChanged"
Cohesion: 0.13
Nodes (20): clearTextureAtlas(), _createSelectionElement(), _fireOnCanvasResize(), _fullRefresh(), handleBlur(), handleCharSizeChanged(), handleDevicePixelRatioChange(), handleFocus() (+12 more)

### Community 63 - "ServiceConfig"
Cohesion: 0.21
Nodes (9): listen(), pending_recovery_never_signals_ready(), ready_is_sent_after_service_binds(), run(), run_interactive(), run_scm(), run_with_ready(), ServiceConfig (+1 more)

### Community 64 - "lock.rs"
Cohesion: 0.18
Nodes (12): LockMode, Opaque, Transparent, Active, lock(), run(), slot(), start() (+4 more)

### Community 65 - "auth.rs"
Cohesion: 0.47
Nodes (8): empty_list_falls_back_to_pinned(), file_with_no_entries_is_an_error(), is_allowed(), is_privileged(), load_allowed(), Master, masters(), privilege_is_explicit_in_the_allow_list()

### Community 67 - "render"
Cohesion: 0.18
Nodes (13): onDidScroll(), _onDidScroll(), _onElementScrollPosition(), _onElementScrollSize(), _onElementSize(), render(), _render(), _renderDomNode() (+5 more)

### Community 68 - "delete"
Cohesion: 0.23
Nodes (12): [(ao=Symbol.iterator,lo=Symbol.toStringTag,ao)](), delete(), _flushCleanupDeleted(), _flushCleanupInserted(), _flushDeleted(), _flushInserted(), forEachByKey(), getKeyIterator() (+4 more)

### Community 69 - "_setCursor"
Cohesion: 0.17
Nodes (12): charPosAbsolute(), cursorCharAbsolute(), cursorPosition(), hVPosition(), linePosAbsolute(), resetModePrivate(), restoreCursor(), saveCursor() (+4 more)

### Community 70 - "terminal.js"
Cohesion: 0.26
Nodes (10): byId(), channelFor(), connect(), fit, setStatus(), shape(), start(), statusEl (+2 more)

### Community 71 - "ns"
Cohesion: 0.27
Nodes (11): accept(), acceptStandardWheelEvent(), _computeScore(), Ea(), _isAlmostInt(), je(), mo(), ns() (+3 more)

### Community 72 - "SharedRing"
Cohesion: 0.20
Nodes (3): new_ring(), SharedRing, SLOT_ALIGN

### Community 73 - "SyntheticCapturer"
Cohesion: 0.25
Nodes (4): Capturer, desktop_dxgi(), synthetic_capture_changes_frames(), SyntheticCapturer

### Community 74 - "._handlerFb"
Cohesion: 0.23
Nodes (11): _createDeadline(), end(), enqueue(), hook(), It(), _process(), _put(), put() (+3 more)

### Community 75 - "Module"
Cohesion: 0.12
Nodes (17): Module, Capture, Chat, Classroom, Clipboard, Demo, Desktop, Discovery (+9 more)

### Community 76 - "_moveCursor"
Cohesion: 0.22
Nodes (9): cursorBackward(), cursorDown(), cursorForward(), cursorNextLine(), cursorPrecedingLine(), cursorUp(), hPositionRelative(), _moveCursor() (+1 more)

### Community 77 - "service/src/files.rs"
Cohesion: 0.17
Nodes (6): FRAME_TIMEOUT, MAX_FILE_BYTES, relay(), relay_checks_order_and_forwards_acknowledged_frames(), relay_refuses_incorrect_digest_before_forwarding_end(), serve()

### Community 78 - "_createAccessibilityTreeNode"
Cohesion: 0.29
Nodes (8): _alignRowWidth(), _announceCharacters(), _createAccessibilityTreeNode(), _handleBoundaryFocus(), _handleResize(), _refreshRowDimensions(), _refreshRowsDimensions(), _renderRows()

### Community 79 - "tests/files.rs"
Cohesion: 0.06
Nodes (24): FileTransferError, Chunk, Digest, Failed, Incomplete, Path, Size, TransferId (+16 more)

### Community 80 - "_log"
Cohesion: 0.29
Nodes (7): debug(), error(), _evalLazyOptionalParams(), info(), _log(), trace(), warn()

### Community 82 - "s"
Cohesion: 0.13
Nodes (14): clone(), co(), computeLeakingDisposables(), r(), create(), fromArray(), fromCharData(), fromError() (+6 more)

### Community 83 - "i"
Cohesion: 0.06
Nodes (47): _bindKeys(), bindMouse(), cancel(), cancelAndSet(), clearSelection(), compositionend(), _createRenderer(), disable() (+39 more)

### Community 84 - "resolve.rs"
Cohesion: 0.21
Nodes (9): addresses(), mac_bytes(), macs(), normalize_mac(), validate_address(), invalid_name_fails(), resolve_endpoint(), resolves_ipv4_literal() (+1 more)

### Community 85 - "_onPointerDown"
Cohesion: 0.27
Nodes (10): delegatePointerDown(), _domNodePointerDown(), Fo(), _onPointerDown(), _pointerDownRelativePosition(), _setDesiredScrollPositionNow(), _sliderOrthogonalPointerPosition(), _sliderPointerDown() (+2 more)

### Community 86 - "vi"
Cohesion: 0.40
Nodes (5): add(), clearAndLeak(), deleteAndLeak(), value(), vi()

### Community 87 - "charAttributes"
Cohesion: 0.40
Nodes (5): charAttributes(), _extractColor(), _processSGR0(), _processUnderline(), _updateAttrColor()

### Community 88 - "t"
Cohesion: 0.15
Nodes (15): addRefreshCallback(), coalesce(), createInstance(), findFirst(), findLast(), findLastMaxBy(), findLastMonotonous(), Fl() (+7 more)

### Community 90 - "_refreshDecorations"
Cohesion: 0.17
Nodes (13): _createElement(), _doRefreshDecorations(), _queueRefresh(), _refreshCanvasDimensions(), _refreshColorZonePadding(), _refreshDecorations(), _refreshDrawConstants(), _refreshDrawHeightConstants() (+5 more)

### Community 91 - "input.rs"
Cohesion: 0.24
Nodes (6): decode(), decodes_events_and_rejects_empty(), inject(), maps_events_to_send_input_flags(), roundtrip(), to_input()

### Community 92 - "addDecoration"
Cohesion: 0.50
Nodes (4): addDecoration(), _addLineToZone(), _lineAdjacentToZone(), _lineIntersectsZone()

### Community 93 - "registerLink"
Cohesion: 0.67
Nodes (4): addLineToLink(), _getEntryIdKey(), registerLink(), _removeMarkerFromLink()

### Community 94 - "wcwidth"
Cohesion: 0.67
Nodes (4): cc(), charProperties(), getStringCellWidth(), wcwidth()

### Community 95 - "protocol/src/lib.rs"
Cohesion: 0.06
Nodes (16): Action, Get, Info, Inject, Lock, Ping, Set, Start (+8 more)

### Community 96 - "_refreshComputedValues"
Cohesion: 0.50
Nodes (4): _refreshComputedValues(), setScrollPosition(), setScrollSize(), setVisibleSize()

### Community 97 - "_setDprAndFireIfDiffers"
Cohesion: 0.67
Nodes (4): _setDprAndFireIfDiffers(), setWindow(), _setWindowResizeListener(), _updateDpr()

### Community 98 - "_setOrReportSpecialColor"
Cohesion: 0.50
Nodes (4): setOrReportBgColor(), setOrReportCursorColor(), setOrReportFgColor(), _setOrReportSpecialColor()

### Community 99 - "Gn"
Cohesion: 0.67
Nodes (3): addTarget(), Gn(), ignoreTarget()

### Community 100 - "areSelectionValuesReversed"
Cohesion: 0.67
Nodes (3): areSelectionValuesReversed(), finalSelectionEnd(), finalSelectionStart()

### Community 101 - "Lt"
Cohesion: 0.67
Nodes (3): execute(), Lt(), Nl()

### Community 102 - "_getJoinedRanges"
Cohesion: 0.67
Nodes (3): getJoinedCharacters(), _getJoinedRanges(), _stringRangesToCellRanges()

### Community 103 - "getSameOriginWindowChain"
Cohesion: 0.67
Nodes (3): getPositionOfChildWindowRelativeToAncestorWindow(), getSameOriginWindowChain(), pa()

### Community 104 - "_handleLinkHover"
Cohesion: 0.67
Nodes (3): _handleLinkHover(), _handleLinkLeave(), _setCellUnderline()

### Community 105 - "_is"
Cohesion: 0.67
Nodes (3): _is(), sendDeviceAttributesPrimary(), sendDeviceAttributesSecondary()

### Community 106 - "_sanitizeAndValidateOption"
Cohesion: 0.67
Nodes (3): _sanitizeAndValidateOption(), sc(), _setupOptions()

### Community 124 - "service/src/lib.rs"
Cohesion: 0.18
Nodes (12): master_ping_roundtrip(), Auth, decode(), denied(), dispatch(), encode(), input_dispatch(), load_identities() (+4 more)

### Community 126 - "_handleMouseUp"
Cohesion: 0.22
Nodes (14): _askForLink(), _checkLinkProviderResult(), _clearCurrentLink(), _createLinkUnderlineEvent(), Ec(), _fireUnderlineEvent(), _handleHover(), _handleMouseUp() (+6 more)

### Community 127 - "onTouchEnd"
Cohesion: 0.48
Nodes (7): dispatchEvent(), inertia(), newGestureEvent(), onTouchEnd(), onTouchMove(), onTouchStart(), Se()

### Community 128 - "createRow"
Cohesion: 0.40
Nodes (6): _addStyle(), _applyMinimumContrast(), createRow(), _getContrastCache(), _isCellInSelection(), qo()

### Community 131 - "scrollLeft"
Cohesion: 0.67
Nodes (3): scrollLeft(), tick(), _tick()

### Community 132 - "plan_rules"
Cohesion: 0.16
Nodes (11): add_rule(), apply(), apply_inner(), Mode, Blacklist, Whitelist, plan_rules(), plan_whitelist_and_blacklist() (+3 more)

### Community 133 - "dispatch"
Cohesion: 0.27
Nodes (10): clear(), dispatch(), history(), normalize_watch(), reply(), sample(), shared(), snapshot() (+2 more)

### Community 134 - "e"
Cohesion: 0.15
Nodes (13): e(), emit(), filter(), forEach(), loadAddon(), map(), modifyColors(), Ol() (+5 more)

### Community 135 - "i"
Cohesion: 0.18
Nodes (12): addOscHandler(), _deliver(), _deliverQueue(), fire(), i(), input(), markAllDirty(), markRangeDirty() (+4 more)

### Community 137 - "message"
Cohesion: 0.27
Nodes (4): MAX_FILE_FRAME, recv(), send(), validate()

### Community 140 - "master-core/src/lib.rs"
Cohesion: 0.13
Nodes (18): command(), Control, decode_media(), distribute_file(), encode_media(), input_lock_state(), network_domain(), recv_media() (+10 more)

### Community 141 - "Host"
Cohesion: 0.22
Nodes (20): Host, block_internet(), clear_applied_state(), commit(), dispatch(), edit_app(), edit_domain(), init() (+12 more)

### Community 142 - "DnsShared"
Cohesion: 0.15
Nodes (13): answer(), dns_proxy_filters_allowed_and_denied(), dns_rcode_roundtrip(), DnsProxy, DnsShared, nxdomain(), qname(), query_for() (+5 more)

### Community 143 - ".update"
Cohesion: 0.25
Nodes (8): Aggregator, conn(), estats_are_accumulated_as_deltas(), EstatsKey, now_ms(), RawConn, Shared, top_n_and_unmapped_sites()

### Community 144 - "resize"
Cohesion: 0.09
Nodes (30): Al(), _batchedMemoryCleanup(), _cancelCallback(), clear(), delegateScrollFromMouseWheelEvent(), dispose(), fillViewportRows(), flush() (+22 more)

### Community 145 - "Ke"
Cohesion: 0.14
Nodes (8): di(), getDisposableData(), getRootParent(), getTrackedDisposables(), Ke, markAsSingleton(), setParent(), trackDisposable()

### Community 147 - "o"
Cohesion: 0.20
Nodes (10): Ba(), _handleColorEvent(), _handleSelectionChange(), Hs(), m(), ml(), o(), Oa() (+2 more)

### Community 148 - "n"
Cohesion: 0.22
Nodes (9): addListener(), event(), forEachDecorationAtCell(), _innerWrite(), l(), n(), _removeListener(), write() (+1 more)

### Community 149 - "_initGlobal"
Cohesion: 0.25
Nodes (9): Cn(), hasSelection(), _initGlobal(), kl(), Mn(), paste(), Pn(), qs() (+1 more)

### Community 150 - "onmouseleave"
Cohesion: 0.25
Nodes (9): ensureVisibility(), _hide(), _onDragEnd(), _onDragStart(), onmouseleave(), onmouseover(), _reveal(), _scheduleHide() (+1 more)

### Community 157 - "connections"
Cohesion: 0.29
Nodes (6): connections(), estats4(), process_path(), query_path(), tcp_table(), udp_table()

### Community 164 - "_initAnimation"
Cohesion: 0.29
Nodes (7): Aa(), acceptScrollDimensions(), as(), _initAnimation(), _initAnimations(), ka(), La()

### Community 166 - "_checkProposedApi"
Cohesion: 0.29
Nodes (7): _checkProposedApi(), deregisterCharacterJoiner(), markers(), registerCharacterJoiner(), registerDecoration(), unicode(), _verifyPositiveIntegers()

### Community 167 - "getWindowId"
Cohesion: 0.38
Nodes (7): getWindowId(), getZoomFactor(), getZoomLevel(), isFullscreen(), setFullscreen(), setZoomFactor(), setZoomLevel()

### Community 168 - "Ci"
Cohesion: 0.40
Nodes (6): Ci(), getCoords(), _getMouseEventScrollAmount(), getMouseReportCoords(), window(), Xo()

### Community 169 - "_updateShouldBeVisible"
Cohesion: 0.40
Nodes (5): _applyVisibilitySetting(), setDomNode(), setShouldBeVisible(), setVisibility(), _updateShouldBeVisible()

### Community 170 - "_handleMouseMove"
Cohesion: 0.40
Nodes (5): _convertViewportColToCharacterIndex(), _getWordAt(), _handleMouseMove(), _isCharWordSeparator(), _selectToWordAt()

### Community 171 - "_performSmoothScrolling"
Cohesion: 0.50
Nodes (5): _performSmoothScrolling(), setScrollDimensions(), setScrollPositionNow(), setScrollPositionSmooth(), _setState()

### Community 172 - "domain_map"
Cohesion: 0.83
Nodes (4): domain_map(), domain_map_records_last_resolution(), domain_snapshot(), record_domain()

### Community 173 - "reset"
Cohesion: 0.67
Nodes (3): oi(), reset(), start()

## Knowledge Gaps
- **59 isolated node(s):** `Transparent`, `Opaque`, `Automatic`, `Blacklist`, `Whitelist` (+54 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 823 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **52 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MasterCore` connect `MasterCore` to `master/src/main.rs`, `crypto/src/lib.rs`, `SocketAddr`, `master-core/src/lib.rs`, `server_endpoint`, `master.rs`, `ping.rs`, `catalog.rs`?**
  _High betweenness centrality (0.015) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `constructor()` (e.g. with `e()` and `i()`) actually correct?**
  _`constructor()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Transparent`, `Opaque`, `Automatic` to the rest of the system?**
  _59 weakly-connected nodes found - possible missing edges._
- **Should `constants.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.022988505747126436 - nodes in this community are weakly interconnected._
- **Why does `Error` connect `error.rs` to `error.rs`, `path`?**
  _High betweenness centrality (0.009) - this node is a cross-community bridge._
- **Are the 11 inferred relationships involving `t()` (e.g. with `addRefreshCallback()` and `coalesce()`) actually correct?**
  _`t()` has 11 INFERRED edges - model-reasoned connections that need verification._
- **Should `transport/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12701612903225806 - nodes in this community are weakly interconnected._