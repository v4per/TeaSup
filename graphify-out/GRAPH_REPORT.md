# Graph Report - TeaSup  (2026-12-26)

## Corpus Check
- 87 files · ~113,085 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 15 file(s) not represented in the graph (top: .proto 8, (none) 2, .toml 2)

## Summary
- 2555 nodes · 5325 edges · 158 communities (104 shown, 54 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 201 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `487577b9`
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
- TerminalSession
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
- e
- ProtocolError
- clearSelection
- terminal.rs
- service/src/files.rs
- r
- svc.rs
- algs
- a
- _getCyclicIndex
- clear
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
- setCell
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
- ipc.rs
- _moveCursor
- discovery.rs
- _createAccessibilityTreeNode
- FileTransferError
- _log
- Action
- i
- resolve.rs
- _onPointerDown
- vi
- charAttributes
- t
- _refreshDecorations
- _refreshCanvasDimensions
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
- plan_rules
- onTouchEnd
- createRow
- scrollLeft
- .parse
- tests/files.rs
- master-core/src/lib.rs
- Host
- DnsShared
- resize
- getRootParent
- tests/file_transfer.rs
- clear_applied_state

## God Nodes (most connected - your core abstractions)
1. `constructor()` - 187 edges
2. `MasterCore` - 42 edges
3. `t()` - 40 edges
4. `e()` - 38 edges
5. `AppState` - 38 edges
6. `Host` - 25 edges
7. `i()` - 24 edges
8. `refresh()` - 23 edges
9. `Identity` - 21 edges
10. `Module` - 21 edges

## Surprising Connections (you probably didn't know these)
- `serve()` --references--> `WorkerConfig`  [INFERRED]
  crates/worker/src/files.rs → crates/worker/src/lib.rs
- `serve_at_root()` --references--> `WorkerConfig`  [INFERRED]
  crates/worker/src/files.rs → crates/worker/src/lib.rs
- `apply()` --references--> `AdapterDns`  [INFERRED]
  crates/service/src/network.rs → crates/service/src/network_recovery.rs
- `snapshot_active()` --references--> `AdapterDns`  [INFERRED]
  crates/service/src/network.rs → crates/service/src/network_recovery.rs
- `recover_after_failure()` --references--> `GenerationStore`  [INFERRED]
  crates/service/src/network.rs → crates/service/src/network_recovery.rs

## Import Cycles
- 1-file cycle: `crates/capture/src/lib.rs -> crates/capture/src/lib.rs`
- 2-file cycle: `crates/video/src/ffmpeg.rs -> crates/video/src/lib.rs -> crates/video/src/ffmpeg.rs`

## Communities (158 total, 54 thin omitted)

### Community 0 - "constants.rs"
Cohesion: 0.02
Nodes (86): ANNOTATE, ATTACH, AUTH_OK, BLOCK_APP, BLOCK_DOMAIN, BLOCK_INTERNET, BROADCAST, CANCEL (+78 more)

### Community 1 - "transport/src/lib.rs"
Cohesion: 0.12
Nodes (12): connect(), echo_client(), echo_server_stream(), err(), key_der(), provider(), read_frame(), recv_media_once() (+4 more)

### Community 2 - "capture/src/lib.rs"
Cohesion: 0.09
Nodes (4): monitor_list_is_consistent(), MonitorInfo, monitors(), outputs()

### Community 3 - "crypto/src/lib.rs"
Cohesion: 0.13
Nodes (9): hex_encode(), Identity, pkcs8_ed25519(), PublicKey, Result, seed_roundtrip(), sign_verify_roundtrip(), tls_identity_generated() (+1 more)

### Community 4 - "discovery/src/lib.rs"
Cohesion: 0.18
Nodes (9): AgentAnnouncement, BROADCAST_MAGIC, BROADCAST_PORT, browse(), default_broadcast_addr(), discover_broadcast(), register(), SERVICE_TYPE (+1 more)

### Community 5 - "traffic.rs"
Cohesion: 0.05
Nodes (37): Aggregator, clear(), conn(), connections(), DEFAULT_TOP_N, dispatch(), domain_map(), domain_map_records_last_resolution() (+29 more)

### Community 6 - "MasterCore"
Cohesion: 0.12
Nodes (9): AgentEntry, CatalogEntry, discover_agents(), lock_input(), MasterCore, parse_addr(), PingResult, WolResult (+1 more)

### Community 8 - "service/src/monitor.rs"
Cohesion: 0.12
Nodes (13): FILE_SLOT, Active, active_slot(), ActiveGuard, call(), clear_active(), error_response(), is_interactive() (+5 more)

### Community 9 - "session.rs"
Cohesion: 0.20
Nodes (12): OwnedHandle, spawn_in_session(), spawn_with_primary(), spawn_worker(), start_user_helper(), UserWorkerToken, winlogon_pid(), winlogon_pid_is_session_scoped() (+4 more)

### Community 10 - "video/src/lib.rs"
Cohesion: 0.21
Nodes (9): bgra_to_rgb(), BgraFrame, Decoder, downscale_bgra(), jpeg_roundtrip_keeps_dimensions(), JpegDecoder, JpegEncoder, monitor_profile_downscales() (+1 more)

### Community 11 - "network_recovery.rs"
Cohesion: 0.06
Nodes (37): AdapterDns, completed_journal_cannot_be_replayed(), DnsConfiguration, Automatic, Static, ensure_rules_absent(), failed_guarded_recovery_keeps_pending_generation(), failed_restore_preserves_journal_and_retries_every_entry() (+29 more)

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
Cohesion: 0.23
Nodes (6): distribute_file_sends_checked_frames_over_quic(), server_endpoint(), tls_identity(), file_frames_roundtrip_over_pinned_quic(), quic_pinned_handshake_and_echo(), wrong_pinned_cert_is_rejected()

### Community 25 - "secure_recovery_dir.rs"
Cohesion: 0.07
Nodes (12): recover_after_failure(), descriptor_string(), FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, lifecycle_lock_excludes_other_owner_until_released(), lock_lifecycle_at(), READ_CONTROL, REPARSE_POINT (+4 more)

### Community 26 - "dpapi.rs"
Cohesion: 0.16
Nodes (7): dpapi_roundtrip(), protect(), unprotect(), Error, load_or_create_identity(), load_seed(), save_seed()

### Community 27 - "network.rs"
Cohesion: 0.06
Nodes (20): Adapter, adapters(), CLSID_POLICY, CLSID_RULE, DISCOVERY_PORT, dns_block_excludes_loopback_and_upstream(), dns_block_remote(), DNS_PORT (+12 more)

### Community 28 - "settings.js"
Cohesion: 0.57
Nodes (6): addRow(), byId(), catalog, collectEntries(), load(), loadIfaces()

### Community 29 - "control.js"
Cohesion: 0.18
Nodes (18): byId(), ctx, flushMoves(), KEYMAP, lockInput(), lockLabel(), lockStateEl, queueMove() (+10 more)

### Community 30 - "catalog.rs"
Cohesion: 0.14
Nodes (15): macs(), normalize_mac(), atomic_replace(), Catalog, CatalogEntry, default_catalog_path(), DEFAULT_PORT, default_port() (+7 more)

### Community 32 - "master/src/main.rs"
Cohesion: 0.09
Nodes (47): ConnectionSettings, ExecRow, add_agent(), agent_addr(), apply_catalog(), AppState, control(), control_input() (+39 more)

### Community 33 - "ControlInput"
Cohesion: 0.39
Nodes (6): ControlInput, Key, MouseButton, MouseMove, Wheel, send_input()

### Community 34 - "worker/src/files.rs"
Cohesion: 0.11
Nodes (17): BACKUP_SEMANTICS, DELETE_ON_CLOSE, documents_directory(), file_frames_reach_user_helper_through_quic_and_ipc(), GENERIC_WRITE_AND_DELETE, helper_accepts_verified_file_through_ipc(), invalid(), lock_root() (+9 more)

### Community 35 - "cli/src/main.rs"
Cohesion: 0.21
Nodes (11): connect_agent(), flag(), flag_num(), flag_string(), load_or_create(), main(), print_traffic(), request() (+3 more)

### Community 37 - "reconcile.rs"
Cohesion: 0.06
Nodes (38): Module, Capture, Chat, Classroom, Clipboard, Demo, Desktop, Discovery (+30 more)

### Community 38 - "worker/src/lib.rs"
Cohesion: 0.12
Nodes (16): dispatch(), hello_frame(), invalid(), is_allowed(), read_token_from_stdin(), serve_stream(), WorkerConfig, main() (+8 more)

### Community 39 - "e"
Cohesion: 0.06
Nodes (40): _applyVisibilitySetting(), buffer(), _createArrow(), _createSlider(), e(), emit(), ensureVisibility(), filter() (+32 more)

### Community 40 - "ProtocolError"
Cohesion: 0.50
Nodes (4): Error, ProtocolError, Empty, TooLarge

### Community 41 - "clearSelection"
Cohesion: 0.06
Nodes (47): _addMouseDownListeners(), _areCoordsInSelection(), _askForLink(), _checkLinkProviderResult(), Ci(), _clearCurrentLink(), _convertViewportColToCharacterIndex(), _createLinkUnderlineEvent() (+39 more)

### Community 45 - "terminal.rs"
Cohesion: 0.06
Nodes (58): Audit, audit_appends_and_hashes(), hash_script(), Attach, attach(), close(), connect_stream(), conpty_shell_roundtrip() (+50 more)

### Community 46 - "service/src/files.rs"
Cohesion: 0.06
Nodes (28): decode_frame(), encode_frame(), FrameError, Io, TooLarge, Truncated, read_frame(), teasup_common::Error (+20 more)

### Community 47 - "r"
Cohesion: 0.07
Nodes (34): fit(), proposeDimensions(), addListener(), Ba(), c(), d(), event(), forEachDecorationAtCell() (+26 more)

### Community 48 - "svc.rs"
Cohesion: 0.14
Nodes (4): run_service(), service_main(), SERVICE_NAME, SERVICE_TYPE

### Community 49 - "algs"
Cohesion: 0.15
Nodes (3): algs(), PinnedClientVerifier, PinnedServerVerifier

### Community 50 - "a"
Cohesion: 0.18
Nodes (12): a(), el(), Fi(), Ga(), gt(), Jo(), Ni(), O (+4 more)

### Community 51 - "_getCyclicIndex"
Cohesion: 0.09
Nodes (24): addCodepointToCell(), Ce(), _createHyperlink(), _finishHyperlink(), get(), _getCurrentLinkId(), _getCyclicIndex(), getString() (+16 more)

### Community 52 - "clear"
Cohesion: 0.09
Nodes (24): Ao(), _cancelCallback(), clear(), digest(), dispose(), flush(), ho(), Ia() (+16 more)

### Community 53 - "_eraseAttrData"
Cohesion: 0.15
Nodes (20): backspace(), deleteChars(), deleteColumns(), deleteLines(), _eraseAttrData(), eraseChars(), _eraseInBufferLine(), eraseInDisplay() (+12 more)

### Community 54 - "worker/src/monitor.rs"
Cohesion: 0.21
Nodes (8): control_pump_emits_frames(), Mode, Control, Monitor, Options, parses_optional_monitor(), pump(), spawn()

### Community 55 - "error.rs"
Cohesion: 0.15
Nodes (12): Error, Config, Crypto, Internal, InvalidInput, Io, Ipc, Protocol (+4 more)

### Community 56 - "_identifier"
Cohesion: 0.07
Nodes (33): addCsiHandler(), addDcsHandler(), addEscHandler(), addOscHandler(), bl(), Bs(), clearCsiHandler(), clearDcsHandler() (+25 more)

### Community 57 - "ffmpeg.rs"
Cohesion: 0.16
Nodes (6): ffmpeg_probe(), FfmpegEncoder, Encoder, Profile, Control, Monitor

### Community 58 - "ping.rs"
Cohesion: 0.26
Nodes (13): TlsIdentity, allowed_masters_file_overrides_pinned_master(), file_distribution_requires_privileged_master(), input_ask(), network_mutation_is_disabled_for_privileged_master(), quic_service_ping_roundtrip(), spawn_server(), terminal_requires_privileged_master() (+5 more)

### Community 59 - "wol.rs"
Cohesion: 0.36
Nodes (7): select_broadcast(), InterfaceInfo, list_interfaces(), magic_packet(), packet_layout(), send_magic_packet(), list_interfaces()

### Community 60 - "IpcFrame"
Cohesion: 0.24
Nodes (10): decode_ipc(), encode_ipc(), recv_file(), recv_frame(), recv_output(), send_frame(), validate_file_frame(), dedicated_file_frames_are_bounded_and_do_not_accept_control() (+2 more)

### Community 62 - "_handleOptionsChanged"
Cohesion: 0.13
Nodes (20): clearTextureAtlas(), _createSelectionElement(), _fireOnCanvasResize(), _fullRefresh(), handleBlur(), handleCharSizeChanged(), handleDevicePixelRatioChange(), handleFocus() (+12 more)

### Community 63 - "ServiceConfig"
Cohesion: 0.23
Nodes (9): listen(), pending_recovery_never_signals_ready(), ready_is_sent_after_service_binds(), run(), run_interactive(), run_scm(), run_with_ready(), ServiceConfig (+1 more)

### Community 64 - "setCell"
Cohesion: 0.21
Nodes (14): deleteCells(), fill(), getAsCharData(), getChars(), getCode(), getWidth(), hasContent(), insertCells() (+6 more)

### Community 65 - "auth.rs"
Cohesion: 0.47
Nodes (8): empty_list_falls_back_to_pinned(), file_with_no_entries_is_an_error(), is_allowed(), is_privileged(), load_allowed(), Master, masters(), privilege_is_explicit_in_the_allow_list()

### Community 67 - "render"
Cohesion: 0.14
Nodes (16): delegateScrollFromMouseWheelEvent(), onDidScroll(), _onDidScroll(), _onElementScrollPosition(), _onElementScrollSize(), _onElementSize(), _onMouseWheel(), render() (+8 more)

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
Nodes (4): Capturer, every_monitor_is_capturable(), synthetic_capture_changes_frames(), SyntheticCapturer

### Community 74 - "._handlerFb"
Cohesion: 0.25
Nodes (10): _createDeadline(), end(), enqueue(), hook(), It(), _put(), put(), _requestCallback() (+2 more)

### Community 76 - "_moveCursor"
Cohesion: 0.22
Nodes (9): cursorBackward(), cursorDown(), cursorForward(), cursorNextLine(), cursorPrecedingLine(), cursorUp(), hPositionRelative(), _moveCursor() (+1 more)

### Community 77 - "discovery.rs"
Cohesion: 0.50
Nodes (3): announcement(), announcement_has_stable_id_and_reported_port(), start()

### Community 78 - "_createAccessibilityTreeNode"
Cohesion: 0.29
Nodes (8): _alignRowWidth(), _announceCharacters(), _createAccessibilityTreeNode(), _handleBoundaryFocus(), _handleResize(), _refreshRowDimensions(), _refreshRowsDimensions(), _renderRows()

### Community 79 - "FileTransferError"
Cohesion: 0.14
Nodes (11): FileTransferError, Chunk, Digest, Failed, Incomplete, Path, Size, TransferId (+3 more)

### Community 80 - "_log"
Cohesion: 0.29
Nodes (7): debug(), error(), _evalLazyOptionalParams(), info(), _log(), trace(), warn()

### Community 82 - "Action"
Cohesion: 0.20
Nodes (10): Action, Get, Info, Inject, Lock, Ping, Set, Start (+2 more)

### Community 83 - "i"
Cohesion: 0.06
Nodes (49): _bindKeys(), bindMouse(), cancel(), cancelAndSet(), _checkProposedApi(), clearSelection(), compositionend(), _createRenderer() (+41 more)

### Community 84 - "resolve.rs"
Cohesion: 0.26
Nodes (7): addresses(), mac_bytes(), validate_address(), invalid_name_fails(), resolve_endpoint(), resolves_ipv4_literal(), resolves_localhost_name()

### Community 85 - "_onPointerDown"
Cohesion: 0.15
Nodes (17): delegatePointerDown(), _domNodePointerDown(), Fo(), getWindowId(), getZoomFactor(), getZoomLevel(), isFullscreen(), _onPointerDown() (+9 more)

### Community 86 - "vi"
Cohesion: 0.40
Nodes (5): add(), clearAndLeak(), deleteAndLeak(), value(), vi()

### Community 87 - "charAttributes"
Cohesion: 0.40
Nodes (5): charAttributes(), _extractColor(), _processSGR0(), _processUnderline(), _updateAttrColor()

### Community 88 - "t"
Cohesion: 0.05
Nodes (43): Aa(), acceptScrollDimensions(), addRefreshCallback(), as(), clone(), co(), coalesce(), computeLeakingDisposables() (+35 more)

### Community 90 - "_refreshDecorations"
Cohesion: 0.25
Nodes (9): _createElement(), _doRefreshDecorations(), _queueRefresh(), _refreshDecorations(), _refreshStyle(), _refreshXPosition(), _renderColorZone(), _renderDecoration() (+1 more)

### Community 91 - "_refreshCanvasDimensions"
Cohesion: 0.50
Nodes (4): _refreshCanvasDimensions(), _refreshColorZonePadding(), _refreshDrawConstants(), _refreshDrawHeightConstants()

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
Cohesion: 0.10
Nodes (4): event(), request(), response(), envelope_roundtrip()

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

### Community 127 - "onTouchEnd"
Cohesion: 0.48
Nodes (7): dispatchEvent(), inertia(), newGestureEvent(), onTouchEnd(), onTouchMove(), onTouchStart(), Se()

### Community 128 - "createRow"
Cohesion: 0.40
Nodes (6): _addStyle(), _applyMinimumContrast(), createRow(), _getContrastCache(), _isCellInSelection(), qo()

### Community 131 - "scrollLeft"
Cohesion: 0.67
Nodes (3): scrollLeft(), tick(), _tick()

### Community 132 - ".parse"
Cohesion: 0.27
Nodes (6): add_rule(), apply_inner(), Mode, Blacklist, Whitelist, plan_whitelist_and_blacklist()

### Community 135 - "tests/files.rs"
Cohesion: 0.30
Nodes (7): begin(), cancelled_transfer_removes_temporary_file_and_holds_directory(), crash_cleanup_child(), end(), invalid_digest_and_existing_destination_never_replace_file(), publishes_only_after_verified_complete_transfer(), rejects_nested_and_traversal_paths()

### Community 140 - "master-core/src/lib.rs"
Cohesion: 0.15
Nodes (19): command(), Control, decode_media(), distribute_file(), encode_media(), input_lock_state(), Monitor, network_domain() (+11 more)

### Community 141 - "Host"
Cohesion: 0.23
Nodes (17): Host, block_internet(), dispatch(), domain_and_app_validation(), edit_app(), edit_domain(), init(), normalize_app() (+9 more)

### Community 142 - "DnsShared"
Cohesion: 0.13
Nodes (15): a_records(), answer(), dns_proxy_filters_allowed_and_denied(), dns_rcode_roundtrip(), DnsProxy, DnsShared, nxdomain(), qname() (+7 more)

### Community 144 - "resize"
Cohesion: 0.11
Nodes (23): Al(), _batchedMemoryCleanup(), Cn(), fillViewportRows(), getBlankLine(), _getCorrectBufferLength(), getNullCell(), hasSelection() (+15 more)

### Community 145 - "getRootParent"
Cohesion: 0.33
Nodes (6): getDisposableData(), getRootParent(), getTrackedDisposables(), markAsSingleton(), setParent(), trackDisposable()

### Community 148 - "tests/file_transfer.rs"
Cohesion: 0.33
Nodes (4): accepts_empty_file_and_rejects_oversized_chunk(), begin(), rejects_bad_offset_size_and_digest(), verifies_contiguous_chunks_and_sha256()

### Community 169 - "clear_applied_state"
Cohesion: 0.27
Nodes (11): apply(), clear_applied_state(), commit(), load_policy(), Policy, policy_roundtrip(), restore_current(), run_stand() (+3 more)

## Knowledge Gaps
- **59 isolated node(s):** `Automatic`, `Blacklist`, `Whitelist`, `Capture`, `Chat` (+54 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 817 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **54 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Action` connect `Action` to `constants.rs`, `reconcile.rs`, `worker/src/lib.rs`, `service/src/files.rs`, `network.rs`, `protocol/src/lib.rs`?**
  _High betweenness centrality (0.019) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `constructor()` (e.g. with `e()` and `i()`) actually correct?**
  _`constructor()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Automatic`, `Blacklist`, `Whitelist` to the rest of the system?**
  _59 weakly-connected nodes found - possible missing edges._
- **Should `constants.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.022988505747126436 - nodes in this community are weakly interconnected._
- **Why does `MasterCore` connect `MasterCore` to `master/src/main.rs`, `crypto/src/lib.rs`, `TerminalSession`, `master-core/src/lib.rs`, `master.rs`, `ping.rs`, `catalog.rs`?**
  _High betweenness centrality (0.008) - this node is a cross-community bridge._
- **Are the 11 inferred relationships involving `t()` (e.g. with `addRefreshCallback()` and `coalesce()`) actually correct?**
  _`t()` has 11 INFERRED edges - model-reasoned connections that need verification._
- **Should `transport/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12183908045977011 - nodes in this community are weakly interconnected._