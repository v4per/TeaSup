# Graph Report - TeaSup  (2026-12-26)

## Corpus Check
- 89 files · ~114,323 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 16 file(s) not represented in the graph (top: .proto 9, (none) 2, .toml 2)

## Summary
- 2587 nodes · 5359 edges · 183 communities (126 shown, 57 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 197 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `ceedb2f2`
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
- secure_recovery_dir.rs
- windows-ci.yml
- network.rs
- settings.js
- control.js
- catalog.rs
- setCell
- master/src/main.rs
- ControlInput
- worker/src/files.rs
- cli/src/main.rs
- reconcile.rs
- worker/src/lib.rs
- e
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
- reset
- ffmpeg.rs
- ping.rs
- wol.rs
- IpcFrame
- ipc.rs
- _handleOptionsChanged
- SecureRecoveryDir
- lock.rs
- auth.rs
- tests/files.rs
- render
- delete
- _setCursor
- terminal.js
- ns
- SharedRing
- SyntheticCapturer
- message
- Module
- _moveCursor
- service/src/files.rs
- _createAccessibilityTreeNode
- FileTransferError
- _log
- Action
- s
- open
- result
- _onPointerDown
- vi
- charAttributes
- t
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
- tests/file_transfer.rs
- i
- message
- master-core/src/lib.rs
- Host
- DnsShared
- .update
- resize
- Ke
- _handleColorEvent
- event
- _initGlobal
- audit.rs
- worker/src/lib.rs
- connections
- _initAnimation
- _checkProposedApi
- getWindowId
- refresh
- keydown
- _bindKeys
- _performSmoothScrolling
- domain_map
- scrollLines
- rows
- getRootParent
- addon-fit.mjs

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
- `hello_frame_carries_session_and_token()` --calls--> `hello_frame()`  [INFERRED]
  crates/worker/tests/worker.rs → crates/worker/src/lib.rs
- `worker_serve_handshake_and_request()` --calls--> `serve_stream()`  [INFERRED]
  crates/worker/tests/worker.rs → crates/worker/src/lib.rs
- `exec()` --calls--> `hash_script()`  [INFERRED]
  crates/service/src/terminal.rs → crates/service/src/audit.rs
- `proposeDimensions()` --indirect_call--> `h()`  [INFERRED]
  ui/vendor/addon-fit.mjs → ui/vendor/xterm.mjs
- `apply()` --references--> `AdapterDns`  [INFERRED]
  crates/service/src/network.rs → crates/service/src/network_recovery.rs

## Import Cycles
- 1-file cycle: `crates/capture/src/lib.rs -> crates/capture/src/lib.rs`
- 2-file cycle: `crates/video/src/ffmpeg.rs -> crates/video/src/lib.rs -> crates/video/src/ffmpeg.rs`

## Communities (183 total, 57 thin omitted)

### Community 0 - "constants.rs"
Cohesion: 0.02
Nodes (86): ANNOTATE, ATTACH, AUTH_OK, BLOCK_APP, BLOCK_DOMAIN, BLOCK_INTERNET, BROADCAST, CANCEL (+78 more)

### Community 1 - "transport/src/lib.rs"
Cohesion: 0.11
Nodes (18): distribute_file_sends_checked_frames_over_quic(), connect(), echo_client(), echo_server_stream(), err(), key_der(), provider(), read_frame() (+10 more)

### Community 2 - "capture/src/lib.rs"
Cohesion: 0.08
Nodes (5): DxgiCapturer, monitor_list_is_consistent(), MonitorInfo, monitors(), outputs()

### Community 3 - "crypto/src/lib.rs"
Cohesion: 0.08
Nodes (16): dpapi_roundtrip(), protect(), unprotect(), Error, hex_encode(), Identity, pkcs8_ed25519(), PublicKey (+8 more)

### Community 4 - "discovery/src/lib.rs"
Cohesion: 0.14
Nodes (12): AgentAnnouncement, BROADCAST_MAGIC, BROADCAST_PORT, browse(), default_broadcast_addr(), discover_broadcast(), register(), SERVICE_TYPE (+4 more)

### Community 5 - "traffic.rs"
Cohesion: 0.06
Nodes (8): DEFAULT_TOP_N, MAX_DOMAINS, MAX_HISTORY, MAX_INTERVAL_MS, MAX_TOP_N, MIN_INTERVAL_MS, TCP_ESTABLISHED, TCP_LISTEN

### Community 6 - "MasterCore"
Cohesion: 0.16
Nodes (8): ConnectionSettings, AgentEntry, CatalogEntry, discover_agents(), lock_input(), MasterCore, PingResult, WolResult

### Community 7 - "SocketAddr"
Cohesion: 0.18
Nodes (5): accept_terminal(), Monitor, parse_addr(), TerminalSession, parse_addr_works()

### Community 8 - "service/src/monitor.rs"
Cohesion: 0.12
Nodes (13): Active, active_slot(), ActiveGuard, call(), clear_active(), error_response(), is_interactive(), relay() (+5 more)

### Community 9 - "session.rs"
Cohesion: 0.20
Nodes (12): OwnedHandle, spawn_in_session(), spawn_with_primary(), spawn_worker(), start_user_helper(), UserWorkerToken, winlogon_pid(), winlogon_pid_is_session_scoped() (+4 more)

### Community 10 - "video/src/lib.rs"
Cohesion: 0.21
Nodes (9): bgra_to_rgb(), BgraFrame, Decoder, downscale_bgra(), jpeg_roundtrip_keeps_dimensions(), JpegDecoder, JpegEncoder, monitor_profile_downscales() (+1 more)

### Community 11 - "network_recovery.rs"
Cohesion: 0.06
Nodes (37): AdapterDns, completed_journal_cannot_be_replayed(), DnsConfiguration, Automatic, Static, ensure_rules_absent(), failed_guarded_recovery_keeps_pending_generation(), failed_restore_preserves_journal_and_retries_every_entry() (+29 more)

### Community 12 - "error.rs"
Cohesion: 0.14
Nodes (3): DeviceId, RequestId, SessionId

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

### Community 25 - "secure_recovery_dir.rs"
Cohesion: 0.09
Nodes (7): descriptor_string(), FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, READ_CONTROL, REPARSE_POINT, SDDL, win_error()

### Community 26 - "windows-ci.yml"
Cohesion: 0.10
Nodes (20): runs-on, steps, timeout-minutes, concurrency, cancel-in-progress, group, jobs, checks (+12 more)

### Community 27 - "network.rs"
Cohesion: 0.05
Nodes (26): a_records(), Adapter, adapters(), CLSID_POLICY, CLSID_RULE, DISCOVERY_PORT, dns_block_excludes_loopback_and_upstream(), dns_block_remote() (+18 more)

### Community 28 - "settings.js"
Cohesion: 0.57
Nodes (6): addRow(), byId(), catalog, collectEntries(), load(), loadIfaces()

### Community 29 - "control.js"
Cohesion: 0.18
Nodes (18): byId(), ctx, flushMoves(), KEYMAP, lockInput(), lockLabel(), lockStateEl, queueMove() (+10 more)

### Community 30 - "catalog.rs"
Cohesion: 0.12
Nodes (18): addresses(), mac_bytes(), macs(), normalize_mac(), validate_address(), atomic_replace(), Catalog, CatalogEntry (+10 more)

### Community 31 - "setCell"
Cohesion: 0.21
Nodes (14): deleteCells(), fill(), getAsCharData(), getChars(), getCode(), getWidth(), hasContent(), insertCells() (+6 more)

### Community 32 - "master/src/main.rs"
Cohesion: 0.09
Nodes (46): ExecRow, add_agent(), agent_addr(), apply_catalog(), AppState, control(), control_input(), ControlSlot (+38 more)

### Community 33 - "ControlInput"
Cohesion: 0.39
Nodes (6): ControlInput, Key, MouseButton, MouseMove, Wheel, send_input()

### Community 34 - "worker/src/files.rs"
Cohesion: 0.11
Nodes (18): BACKUP_SEMANTICS, DELETE_ON_CLOSE, documents_directory(), file_frames_reach_user_helper_through_quic_and_ipc(), GENERIC_WRITE_AND_DELETE, helper_accepts_verified_file_through_ipc(), invalid(), lock_root() (+10 more)

### Community 35 - "cli/src/main.rs"
Cohesion: 0.18
Nodes (11): connect_agent(), flag(), flag_num(), flag_string(), load_or_create(), main(), print_traffic(), request() (+3 more)

### Community 37 - "reconcile.rs"
Cohesion: 0.15
Nodes (12): LockMode, Opaque, Transparent, clear_state(), Held, invalid_state_file_means_unlocked(), lock_without_session_keeps_state_and_reports_pending(), persisted_lock_is_restored_as_pending() (+4 more)

### Community 38 - "worker/src/lib.rs"
Cohesion: 0.12
Nodes (3): allow_list_is_session_scoped(), hello_frame_carries_session_and_token(), worker_serve_handshake_and_request()

### Community 39 - "e"
Cohesion: 0.09
Nodes (28): buffer(), _createArrow(), _createSlider(), e(), emit(), filter(), forEach(), loadAddon() (+20 more)

### Community 40 - "ProtocolError"
Cohesion: 0.50
Nodes (4): Error, ProtocolError, Empty, TooLarge

### Community 41 - "handleMouseDown"
Cohesion: 0.07
Nodes (36): _addMouseDownListeners(), _areCoordsInSelection(), Ci(), _convertViewportColToCharacterIndex(), _dragScroll(), Ec(), _fireEventIfSelectionChanged(), _fireOnSelectionChange() (+28 more)

### Community 45 - "terminal.rs"
Cohesion: 0.07
Nodes (55): Attach, attach(), close(), connect_stream(), conpty_shell_roundtrip(), create_shell(), DEFAULT_COLS, DEFAULT_ROWS (+47 more)

### Community 46 - "FrameError"
Cohesion: 0.14
Nodes (12): decode_frame(), encode_frame(), FrameError, Io, TooLarge, Truncated, read_frame(), teasup_common::Error (+4 more)

### Community 47 - "r"
Cohesion: 0.12
Nodes (23): Ba(), d(), forEachDecorationAtCell(), h(), _handleSelectionChange(), _innerWrite(), k(), l() (+15 more)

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

### Community 52 - "update"
Cohesion: 0.10
Nodes (22): Ao(), _cancelCallback(), clear(), digest(), dispose(), flush(), ho(), Ia() (+14 more)

### Community 53 - "_eraseAttrData"
Cohesion: 0.15
Nodes (20): backspace(), deleteChars(), deleteColumns(), deleteLines(), _eraseAttrData(), eraseChars(), _eraseInBufferLine(), eraseInDisplay() (+12 more)

### Community 54 - "worker/src/monitor.rs"
Cohesion: 0.17
Nodes (9): Capturer, control_pump_emits_frames(), Mode, Control, Monitor, Options, parses_optional_monitor(), pump() (+1 more)

### Community 55 - "error.rs"
Cohesion: 0.12
Nodes (14): load_toml(), parse_toml(), Error, Config, Crypto, Internal, InvalidInput, Io (+6 more)

### Community 56 - "reset"
Cohesion: 0.08
Nodes (29): addCsiHandler(), addEscHandler(), bl(), Bs(), clearCsiHandler(), clearDcsHandler(), clearEscHandler(), _createDeadline() (+21 more)

### Community 57 - "ffmpeg.rs"
Cohesion: 0.16
Nodes (6): ffmpeg_probe(), FfmpegEncoder, Encoder, Profile, Control, Monitor

### Community 58 - "ping.rs"
Cohesion: 0.28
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

### Community 63 - "SecureRecoveryDir"
Cohesion: 0.22
Nodes (5): recover_after_failure(), lifecycle_lock_excludes_other_owner_until_released(), lock_lifecycle_at(), SecureRecoveryDir, wide()

### Community 64 - "lock.rs"
Cohesion: 0.29
Nodes (9): Active, lock(), run(), slot(), start(), state_text(), stop(), unlock() (+1 more)

### Community 65 - "auth.rs"
Cohesion: 0.47
Nodes (8): empty_list_falls_back_to_pinned(), file_with_no_entries_is_an_error(), is_allowed(), is_privileged(), load_allowed(), Master, masters(), privilege_is_explicit_in_the_allow_list()

### Community 66 - "tests/files.rs"
Cohesion: 0.30
Nodes (7): begin(), cancelled_transfer_removes_temporary_file_and_holds_directory(), crash_cleanup_child(), end(), invalid_digest_and_existing_destination_never_replace_file(), publishes_only_after_verified_complete_transfer(), rejects_nested_and_traversal_paths()

### Community 67 - "render"
Cohesion: 0.08
Nodes (28): _applyVisibilitySetting(), delegateScrollFromMouseWheelEvent(), ensureVisibility(), _hide(), onDidScroll(), _onDidScroll(), _onDragEnd(), _onDragStart() (+20 more)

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
Cohesion: 0.24
Nodes (4): desktop_dxgi(), every_monitor_is_capturable(), synthetic_capture_changes_frames(), SyntheticCapturer

### Community 75 - "Module"
Cohesion: 0.12
Nodes (17): Module, Capture, Chat, Classroom, Clipboard, Demo, Desktop, Discovery (+9 more)

### Community 76 - "_moveCursor"
Cohesion: 0.22
Nodes (9): cursorBackward(), cursorDown(), cursorForward(), cursorNextLine(), cursorPrecedingLine(), cursorUp(), hPositionRelative(), _moveCursor() (+1 more)

### Community 77 - "service/src/files.rs"
Cohesion: 0.17
Nodes (7): FILE_SLOT, FRAME_TIMEOUT, MAX_FILE_BYTES, relay(), relay_checks_order_and_forwards_acknowledged_frames(), relay_refuses_incorrect_digest_before_forwarding_end(), serve()

### Community 78 - "_createAccessibilityTreeNode"
Cohesion: 0.29
Nodes (8): _alignRowWidth(), _announceCharacters(), _createAccessibilityTreeNode(), _handleBoundaryFocus(), _handleResize(), _refreshRowDimensions(), _refreshRowsDimensions(), _renderRows()

### Community 79 - "FileTransferError"
Cohesion: 0.14
Nodes (11): FileTransferError, Chunk, Digest, Failed, Incomplete, Path, Size, TransferId (+3 more)

### Community 80 - "_log"
Cohesion: 0.29
Nodes (7): debug(), error(), _evalLazyOptionalParams(), info(), _log(), trace(), warn()

### Community 81 - "Action"
Cohesion: 0.20
Nodes (10): Action, Get, Info, Inject, Lock, Ping, Set, Start (+2 more)

### Community 82 - "s"
Cohesion: 0.14
Nodes (14): c(), clone(), create(), fr(), fromArray(), fromCharData(), fromError(), Kn() (+6 more)

### Community 83 - "open"
Cohesion: 0.18
Nodes (11): bindMouse(), _createRenderer(), focus(), _handleScreenReaderModeOptionChange(), _keyUp(), onCursorMove(), onResize(), open() (+3 more)

### Community 84 - "result"
Cohesion: 0.48
Nodes (4): invalid_name_fails(), resolve_endpoint(), resolves_ipv4_literal(), resolves_localhost_name()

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
Cohesion: 0.12
Nodes (19): addRefreshCallback(), co(), coalesce(), computeLeakingDisposables(), r(), createInstance(), findFirst(), findLast() (+11 more)

### Community 90 - "_refreshDecorations"
Cohesion: 0.17
Nodes (13): _createElement(), _doRefreshDecorations(), _queueRefresh(), _refreshCanvasDimensions(), _refreshColorZonePadding(), _refreshDecorations(), _refreshDrawConstants(), _refreshDrawHeightConstants() (+5 more)

### Community 91 - "input.rs"
Cohesion: 0.27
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
Cohesion: 0.12
Nodes (21): master_ping_roundtrip(), Auth, decode(), denied(), dispatch(), encode(), input_dispatch(), listen() (+13 more)

### Community 126 - "_handleMouseUp"
Cohesion: 0.29
Nodes (11): _askForLink(), _checkLinkProviderResult(), _clearCurrentLink(), _createLinkUnderlineEvent(), _fireUnderlineEvent(), _handleHover(), _handleNewLink(), _linkAtPosition() (+3 more)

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
Cohesion: 0.15
Nodes (13): add_rule(), apply(), apply_inner(), load_policy(), Mode, Blacklist, Whitelist, plan_rules() (+5 more)

### Community 133 - "dispatch"
Cohesion: 0.27
Nodes (10): clear(), dispatch(), history(), normalize_watch(), reply(), sample(), shared(), snapshot() (+2 more)

### Community 134 - "tests/file_transfer.rs"
Cohesion: 0.33
Nodes (4): accepts_empty_file_and_rejects_oversized_chunk(), begin(), rejects_bad_offset_size_and_digest(), verifies_contiguous_chunks_and_sha256()

### Community 135 - "i"
Cohesion: 0.14
Nodes (15): addDcsHandler(), addOscHandler(), _deliver(), _deliverQueue(), fire(), i(), input(), markAllDirty() (+7 more)

### Community 137 - "message"
Cohesion: 0.36
Nodes (4): MAX_FILE_FRAME, recv(), send(), validate()

### Community 140 - "master-core/src/lib.rs"
Cohesion: 0.13
Nodes (18): command(), Control, decode_media(), distribute_file(), encode_media(), input_lock_state(), network_domain(), recv_media() (+10 more)

### Community 141 - "Host"
Cohesion: 0.24
Nodes (19): Host, block_internet(), clear_applied_state(), commit(), dispatch(), edit_app(), edit_domain(), init() (+11 more)

### Community 142 - "DnsShared"
Cohesion: 0.15
Nodes (13): answer(), dns_proxy_filters_allowed_and_denied(), dns_rcode_roundtrip(), DnsProxy, DnsShared, nxdomain(), qname(), query_for() (+5 more)

### Community 143 - ".update"
Cohesion: 0.25
Nodes (8): Aggregator, conn(), estats_are_accumulated_as_deltas(), EstatsKey, now_ms(), RawConn, Shared, top_n_and_unmapped_sites()

### Community 144 - "resize"
Cohesion: 0.15
Nodes (17): Al(), _batchedMemoryCleanup(), Cn(), fillViewportRows(), getBlankLine(), _getCorrectBufferLength(), getNullCell(), kl() (+9 more)

### Community 147 - "_handleColorEvent"
Cohesion: 0.67
Nodes (3): _handleColorEvent(), Hs(), ml()

### Community 148 - "event"
Cohesion: 0.67
Nodes (3): addListener(), event(), _removeListener()

### Community 149 - "_initGlobal"
Cohesion: 0.50
Nodes (5): hasSelection(), _initGlobal(), Mn(), Pn(), Vs()

### Community 150 - "audit.rs"
Cohesion: 0.31
Nodes (3): Audit, audit_appends_and_hashes(), hash_script()

### Community 154 - "worker/src/lib.rs"
Cohesion: 0.44
Nodes (7): dispatch(), hello_frame(), invalid(), is_allowed(), read_token_from_stdin(), serve_stream(), main()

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

### Community 168 - "refresh"
Cohesion: 0.25
Nodes (9): clearSelection(), disable(), _handleBufferActivate(), _handleTextAreaBlur(), handleTrim(), _handleTrim(), refresh(), _refresh() (+1 more)

### Community 169 - "keydown"
Cohesion: 0.22
Nodes (9): compositionend(), _finalizeComposition(), _handleAnyTextareaChanges(), _handleTextAreaFocus(), Il(), keydown(), scrollToBottom(), selectAll() (+1 more)

### Community 170 - "_bindKeys"
Cohesion: 0.33
Nodes (7): _bindKeys(), cancel(), cancelAndSet(), _inputEvent(), _isThirdLevelShift(), _keyPress(), onRender()

### Community 171 - "_performSmoothScrolling"
Cohesion: 0.50
Nodes (5): _performSmoothScrolling(), setScrollDimensions(), setScrollPositionNow(), setScrollPositionSmooth(), _setState()

### Community 172 - "domain_map"
Cohesion: 0.83
Nodes (4): domain_map(), domain_map_records_last_resolution(), domain_snapshot(), record_domain()

### Community 173 - "scrollLines"
Cohesion: 0.38
Nodes (7): registerMarker(), scrollLines(), scrollPages(), scrollToLine(), scrollToTop(), select(), _verifyIntegers()

### Community 176 - "getRootParent"
Cohesion: 0.33
Nodes (6): getDisposableData(), getRootParent(), getTrackedDisposables(), markAsSingleton(), setParent(), trackDisposable()

## Knowledge Gaps
- **59 isolated node(s):** `PowerShell`, `Cmd`, `Data`, `Automatic`, `Blacklist` (+54 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 840 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **57 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Identity` connect `crypto/src/lib.rs` to `transport/src/lib.rs`, `cli/src/main.rs`, `MasterCore`, `master-core/src/lib.rs`, `server_endpoint`, `service/src/lib.rs`?**
  _High betweenness centrality (0.013) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `constructor()` (e.g. with `e()` and `i()`) actually correct?**
  _`constructor()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `PowerShell`, `Cmd`, `Data` to the rest of the system?**
  _59 weakly-connected nodes found - possible missing edges._
- **Should `constants.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.022988505747126436 - nodes in this community are weakly interconnected._
- **Why does `Module` connect `Module` to `constants.rs`, `reconcile.rs`, `worker/src/lib.rs`, `FrameError`, `worker/src/lib.rs`, `protocol/src/lib.rs`?**
  _High betweenness centrality (0.011) - this node is a cross-community bridge._
- **Are the 11 inferred relationships involving `t()` (e.g. with `addRefreshCallback()` and `coalesce()`) actually correct?**
  _`t()` has 11 INFERRED edges - model-reasoned connections that need verification._
- **Should `transport/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11428571428571428 - nodes in this community are weakly interconnected._