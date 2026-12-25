# Graph Report - TeaSup  (2026-12-25)

## Corpus Check
- 81 files · ~106,149 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 15 file(s) not represented in the graph (top: .proto 8, (none) 2, .toml 2)

## Summary
- 2443 nodes · 5058 edges · 163 communities (118 shown, 45 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 177 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `237ccc28`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- constants.rs
- transport/src/lib.rs
- capture/src/lib.rs
- crypto/src/lib.rs
- discovery/src/lib.rs
- traffic.rs
- worker/src/lib.rs
- AgentEntry
- super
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
- wol.rs
- secure_recovery_dir.rs
- cli/src/main.rs
- network.rs
- settings.js
- control.js
- reconcile.rs
- ControlInput
- master/src/main.rs
- service/src/lib.rs
- cli/src/main.rs
- service/src/monitor.rs
- FrameError
- _register
- ProtocolError
- clearSelection
- terminal.rs
- Connection
- r
- lock.rs
- algs
- a
- _getCyclicIndex
- resize
- _eraseAttrData
- worker/src/monitor.rs
- error.rs
- _identifier
- ffmpeg.rs
- ping.rs
- Module
- dispatch
- dpapi.rs
- _handleOptionsChanged
- MasterCore
- setCell
- auth.rs
- input.rs
- render
- delete
- _setCursor
- terminal.js
- ns
- .update
- SyntheticCapturer
- SecureRecoveryDir
- relay
- _moveCursor
- ._handlerFb
- _createAccessibilityTreeNode
- audit.rs
- _log
- ServiceConfig
- onTouchEnd
- getWindowId
- resolve.rs
- _onPointerDown
- vi
- charAttributes
- s
- _refreshDecorations
- open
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
- svc.rs
- t
- Action
- n
- createRow
- Ke
- _performSmoothScrolling
- SharedRing
- plan_rules
- DxgiCapturer
- .parse
- i
- scrollLeft
- windowOptions
- onmouseleave
- MediaFrame
- Host
- DnsShared
- getNullCell
- connections
- run_stand
- addon-fit.mjs
- _updateShouldBeVisible
- domain_map
- event
- rows

## God Nodes (most connected - your core abstractions)
1. `constructor()` - 187 edges
2. `MasterCore` - 41 edges
3. `t()` - 40 edges
4. `e()` - 38 edges
5. `AppState` - 37 edges
6. `i()` - 24 edges
7. `Host` - 24 edges
8. `Module` - 24 edges
9. `refresh()` - 23 edges
10. `commit()` - 21 edges

## Surprising Connections (you probably didn't know these)
- `connect_agent()` --calls--> `client_endpoint()`  [INFERRED]
  crates/cli/src/main.rs → crates/transport/src/lib.rs
- `proposeDimensions()` --indirect_call--> `h()`  [INFERRED]
  ui/vendor/addon-fit.mjs → ui/vendor/xterm.mjs
- `apply()` --references--> `AdapterDns`  [INFERRED]
  crates/service/src/network.rs → crates/service/src/network_recovery.rs
- `snapshot_active()` --references--> `AdapterDns`  [INFERRED]
  crates/service/src/network.rs → crates/service/src/network_recovery.rs
- `recover_after_failure()` --references--> `GenerationStore`  [INFERRED]
  crates/service/src/network.rs → crates/service/src/network_recovery.rs

## Import Cycles
- 1-file cycle: `crates/capture/src/lib.rs -> crates/capture/src/lib.rs`
- 2-file cycle: `crates/video/src/ffmpeg.rs -> crates/video/src/lib.rs -> crates/video/src/ffmpeg.rs`

## Communities (163 total, 45 thin omitted)

### Community 0 - "constants.rs"
Cohesion: 0.02
Nodes (86): ANNOTATE, ATTACH, AUTH_OK, BLOCK_APP, BLOCK_DOMAIN, BLOCK_INTERNET, BROADCAST, CANCEL (+78 more)

### Community 1 - "transport/src/lib.rs"
Cohesion: 0.13
Nodes (18): TlsIdentity, client_endpoint(), connect(), echo_client(), echo_server_stream(), err(), key_der(), provider() (+10 more)

### Community 2 - "capture/src/lib.rs"
Cohesion: 0.09
Nodes (4): monitor_list_is_consistent(), MonitorInfo, monitors(), outputs()

### Community 3 - "crypto/src/lib.rs"
Cohesion: 0.13
Nodes (9): hex_encode(), Identity, pkcs8_ed25519(), PublicKey, Result, seed_roundtrip(), sign_verify_roundtrip(), tls_identity_generated() (+1 more)

### Community 4 - "discovery/src/lib.rs"
Cohesion: 0.19
Nodes (9): AgentAnnouncement, BROADCAST_MAGIC, BROADCAST_PORT, browse(), default_broadcast_addr(), discover_broadcast(), register(), SERVICE_TYPE (+1 more)

### Community 5 - "traffic.rs"
Cohesion: 0.06
Nodes (8): DEFAULT_TOP_N, MAX_DOMAINS, MAX_HISTORY, MAX_INTERVAL_MS, MAX_TOP_N, MIN_INTERVAL_MS, TCP_ESTABLISHED, TCP_LISTEN

### Community 6 - "worker/src/lib.rs"
Cohesion: 0.12
Nodes (10): pipe_name(), pipe_name_is_session_scoped(), hello_frame(), invalid(), read_token_from_stdin(), serve_stream(), WorkerConfig, main() (+2 more)

### Community 7 - "AgentEntry"
Cohesion: 0.15
Nodes (5): default_catalog_path(), AgentEntry, CatalogEntry, discover_agents(), lock_input()

### Community 8 - "super"
Cohesion: 0.22
Nodes (6): addresses(), mac_bytes(), validate_address(), announcement(), announcement_has_stable_id_and_reported_port(), start()

### Community 9 - "session.rs"
Cohesion: 0.20
Nodes (9): OwnedHandle, spawn_in_session(), spawn_worker(), winlogon_pid(), winlogon_pid_is_session_scoped(), WinWorker, Worker, Tokio (+1 more)

### Community 10 - "video/src/lib.rs"
Cohesion: 0.21
Nodes (9): bgra_to_rgb(), BgraFrame, Decoder, downscale_bgra(), jpeg_roundtrip_keeps_dimensions(), JpegDecoder, JpegEncoder, monitor_profile_downscales() (+1 more)

### Community 11 - "network_recovery.rs"
Cohesion: 0.07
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
Cohesion: 0.17
Nodes (16): attachDomainButton(), byId(), createCard(), execDialog, execStatus, fmtBytes(), loadTraffic(), refresh() (+8 more)

### Community 19 - "ipc/src/lib.rs"
Cohesion: 0.08
Nodes (7): accept(), client_pid(), connect_client(), create_server(), current_user_sid(), PIPE_FRAME_MAX, wide()

### Community 23 - "constructor"
Cohesion: 0.03
Nodes (63): addEncoding(), addProtocol(), _afterResize(), _arrowPointerDown(), bell(), ca(), carriageReturn(), _checkReadonlyOptions() (+55 more)

### Community 24 - "wol.rs"
Cohesion: 0.26
Nodes (8): select_broadcast(), WolResult, InterfaceInfo, list_interfaces(), magic_packet(), packet_layout(), send_magic_packet(), list_interfaces()

### Community 25 - "secure_recovery_dir.rs"
Cohesion: 0.09
Nodes (7): FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, lifecycle_lock_excludes_other_owner_until_released(), lock_lifecycle_at(), READ_CONTROL, REPARSE_POINT, SDDL

### Community 26 - "cli/src/main.rs"
Cohesion: 0.18
Nodes (7): dispatch(), is_allowed(), allow_list_is_session_scoped(), dispatch_accepts_capture_start(), dispatch_handles_input_lock_commands_without_hooks(), dispatch_lists_monitors(), dispatch_rejects_host_module()

### Community 27 - "network.rs"
Cohesion: 0.04
Nodes (21): a_records(), Adapter, adapters(), CLSID_POLICY, CLSID_RULE, DISCOVERY_PORT, dns_block_remote(), DNS_PORT (+13 more)

### Community 28 - "settings.js"
Cohesion: 0.57
Nodes (6): addRow(), byId(), catalog, collectEntries(), load(), loadIfaces()

### Community 29 - "control.js"
Cohesion: 0.18
Nodes (18): byId(), ctx, flushMoves(), KEYMAP, lockInput(), lockLabel(), lockStateEl, queueMove() (+10 more)

### Community 30 - "reconcile.rs"
Cohesion: 0.15
Nodes (9): clear_state(), Held, invalid_state_file_means_unlocked(), lock_without_session_keeps_state_and_reports_pending(), persisted_lock_is_restored_as_pending(), read_state(), Reconcile, state_dir() (+1 more)

### Community 31 - "ControlInput"
Cohesion: 0.46
Nodes (6): ControlInput, Key, MouseButton, MouseMove, Wheel, send_input()

### Community 32 - "master/src/main.rs"
Cohesion: 0.07
Nodes (60): macs(), normalize_mac(), atomic_replace(), Catalog, CatalogEntry, ConnectionSettings, DEFAULT_PORT, default_port() (+52 more)

### Community 33 - "service/src/lib.rs"
Cohesion: 0.24
Nodes (10): master_ping_roundtrip(), Auth, decode(), denied(), dispatch(), encode(), input_dispatch(), load_identities() (+2 more)

### Community 35 - "cli/src/main.rs"
Cohesion: 0.21
Nodes (11): connect_agent(), flag(), flag_num(), flag_string(), load_or_create(), main(), print_traffic(), request() (+3 more)

### Community 37 - "service/src/monitor.rs"
Cohesion: 0.15
Nodes (12): Active, active_slot(), ActiveGuard, call(), clear_active(), error_response(), is_interactive(), relay() (+4 more)

### Community 38 - "FrameError"
Cohesion: 0.13
Nodes (12): decode_frame(), encode_frame(), FrameError, Io, TooLarge, Truncated, read_frame(), teasup_common::Error (+4 more)

### Community 39 - "_register"
Cohesion: 0.10
Nodes (26): buffer(), _createArrow(), _createSlider(), e(), emit(), filter(), forEach(), loadAddon() (+18 more)

### Community 40 - "ProtocolError"
Cohesion: 0.50
Nodes (4): Error, ProtocolError, Empty, TooLarge

### Community 41 - "clearSelection"
Cohesion: 0.06
Nodes (45): _addMouseDownListeners(), _areCoordsInSelection(), _askForLink(), _checkLinkProviderResult(), Ci(), _clearCurrentLink(), _convertViewportColToCharacterIndex(), _createLinkUnderlineEvent() (+37 more)

### Community 45 - "terminal.rs"
Cohesion: 0.07
Nodes (56): hash_script(), Attach, attach(), close(), connect_stream(), conpty_shell_roundtrip(), create_shell(), DEFAULT_COLS (+48 more)

### Community 46 - "Connection"
Cohesion: 0.14
Nodes (14): command(), Control, input_lock_state(), network_domain(), send_request(), terminal_close(), terminal_request(), terminal_resize() (+6 more)

### Community 47 - "r"
Cohesion: 0.17
Nodes (15): c(), d(), fr(), k(), Kn(), _logSlowResolvingAsync(), m(), p() (+7 more)

### Community 48 - "lock.rs"
Cohesion: 0.18
Nodes (12): LockMode, Opaque, Transparent, Active, lock(), run(), slot(), start() (+4 more)

### Community 49 - "algs"
Cohesion: 0.15
Nodes (3): algs(), PinnedClientVerifier, PinnedServerVerifier

### Community 50 - "a"
Cohesion: 0.18
Nodes (12): a(), el(), Fi(), Ga(), gt(), Jo(), Ni(), O (+4 more)

### Community 51 - "_getCyclicIndex"
Cohesion: 0.09
Nodes (24): addCodepointToCell(), Ce(), _createHyperlink(), _finishHyperlink(), get(), _getCurrentLinkId(), _getCyclicIndex(), getString() (+16 more)

### Community 52 - "resize"
Cohesion: 0.18
Nodes (12): Ao(), digest(), Ia(), is(), ko(), Lo(), _push(), rs() (+4 more)

### Community 53 - "_eraseAttrData"
Cohesion: 0.15
Nodes (20): backspace(), deleteChars(), deleteColumns(), deleteLines(), _eraseAttrData(), eraseChars(), _eraseInBufferLine(), eraseInDisplay() (+12 more)

### Community 54 - "worker/src/monitor.rs"
Cohesion: 0.18
Nodes (8): control_pump_emits_frames(), Mode, Control, Monitor, Options, parses_optional_monitor(), pump(), spawn()

### Community 55 - "error.rs"
Cohesion: 0.12
Nodes (14): load_toml(), parse_toml(), Error, Config, Crypto, Internal, InvalidInput, Io (+6 more)

### Community 56 - "_identifier"
Cohesion: 0.12
Nodes (16): addCsiHandler(), addDcsHandler(), addEscHandler(), bl(), Bs(), clearCsiHandler(), clearDcsHandler(), clearEscHandler() (+8 more)

### Community 57 - "ffmpeg.rs"
Cohesion: 0.16
Nodes (6): ffmpeg_probe(), FfmpegEncoder, Encoder, Profile, Control, Monitor

### Community 58 - "ping.rs"
Cohesion: 0.17
Nodes (10): allowed_masters_file_overrides_pinned_master(), input_ask(), network_mutation_is_disabled_for_privileged_master(), quic_service_ping_roundtrip(), spawn_server(), terminal_requires_privileged_master(), traffic_requires_privileged_master(), traffic_snapshot_returns_report_for_privileged_master() (+2 more)

### Community 59 - "Module"
Cohesion: 0.12
Nodes (17): Module, Capture, Chat, Classroom, Clipboard, Demo, Desktop, Discovery (+9 more)

### Community 60 - "dispatch"
Cohesion: 0.27
Nodes (10): clear(), dispatch(), history(), normalize_watch(), reply(), sample(), shared(), snapshot() (+2 more)

### Community 61 - "dpapi.rs"
Cohesion: 0.17
Nodes (6): dpapi_roundtrip(), protect(), unprotect(), load_or_create_identity(), load_seed(), save_seed()

### Community 62 - "_handleOptionsChanged"
Cohesion: 0.13
Nodes (20): clearTextureAtlas(), _createSelectionElement(), _fireOnCanvasResize(), _fullRefresh(), handleBlur(), handleCharSizeChanged(), handleDevicePixelRatioChange(), handleFocus() (+12 more)

### Community 63 - "MasterCore"
Cohesion: 0.21
Nodes (6): accept_terminal(), MasterCore, parse_addr(), PingResult, start_capture(), parse_addr_works()

### Community 64 - "setCell"
Cohesion: 0.21
Nodes (14): deleteCells(), fill(), getAsCharData(), getChars(), getCode(), getWidth(), hasContent(), insertCells() (+6 more)

### Community 65 - "auth.rs"
Cohesion: 0.47
Nodes (8): empty_list_falls_back_to_pinned(), file_with_no_entries_is_an_error(), is_allowed(), is_privileged(), load_allowed(), Master, masters(), privilege_is_explicit_in_the_allow_list()

### Community 66 - "input.rs"
Cohesion: 0.22
Nodes (6): decode(), decodes_events_and_rejects_empty(), inject(), maps_events_to_send_input_flags(), roundtrip(), to_input()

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

### Community 72 - ".update"
Cohesion: 0.25
Nodes (8): Aggregator, conn(), estats_are_accumulated_as_deltas(), EstatsKey, now_ms(), RawConn, Shared, top_n_and_unmapped_sites()

### Community 73 - "SyntheticCapturer"
Cohesion: 0.25
Nodes (4): Capturer, desktop_dxgi(), synthetic_capture_changes_frames(), SyntheticCapturer

### Community 74 - "SecureRecoveryDir"
Cohesion: 0.23
Nodes (5): recover_after_failure(), descriptor_string(), SecureRecoveryDir, wide(), win_error()

### Community 75 - "relay"
Cohesion: 0.33
Nodes (7): decode_ipc(), encode_ipc(), recv_frame(), recv_output(), send_frame(), ipc_frame_codec_roundtrip(), ipc_pipe_roundtrip()

### Community 76 - "_moveCursor"
Cohesion: 0.22
Nodes (9): cursorBackward(), cursorDown(), cursorForward(), cursorNextLine(), cursorPrecedingLine(), cursorUp(), hPositionRelative(), _moveCursor() (+1 more)

### Community 77 - "._handlerFb"
Cohesion: 0.23
Nodes (11): _createDeadline(), end(), enqueue(), hook(), It(), _process(), _put(), put() (+3 more)

### Community 78 - "_createAccessibilityTreeNode"
Cohesion: 0.29
Nodes (8): _alignRowWidth(), _announceCharacters(), _createAccessibilityTreeNode(), _handleBoundaryFocus(), _handleResize(), _refreshRowDimensions(), _refreshRowsDimensions(), _renderRows()

### Community 80 - "_log"
Cohesion: 0.29
Nodes (7): debug(), error(), _evalLazyOptionalParams(), info(), _log(), trace(), warn()

### Community 81 - "ServiceConfig"
Cohesion: 0.19
Nodes (9): listen(), pending_recovery_never_signals_ready(), ready_is_sent_after_service_binds(), run(), run_interactive(), run_scm(), run_with_ready(), ServiceConfig (+1 more)

### Community 82 - "onTouchEnd"
Cohesion: 0.48
Nodes (7): dispatchEvent(), inertia(), newGestureEvent(), onTouchEnd(), onTouchMove(), onTouchStart(), Se()

### Community 83 - "getWindowId"
Cohesion: 0.38
Nodes (7): getWindowId(), getZoomFactor(), getZoomLevel(), isFullscreen(), setFullscreen(), setZoomFactor(), setZoomLevel()

### Community 84 - "resolve.rs"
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

### Community 88 - "s"
Cohesion: 0.07
Nodes (27): Aa(), acceptScrollDimensions(), as(), clone(), co(), computeLeakingDisposables(), r(), create() (+19 more)

### Community 90 - "_refreshDecorations"
Cohesion: 0.17
Nodes (13): _createElement(), _doRefreshDecorations(), _queueRefresh(), _refreshCanvasDimensions(), _refreshColorZonePadding(), _refreshDecorations(), _refreshDrawConstants(), _refreshDrawHeightConstants() (+5 more)

### Community 91 - "open"
Cohesion: 0.07
Nodes (37): _bindKeys(), bindMouse(), cancel(), cancelAndSet(), Cn(), compositionend(), _createRenderer(), _finalizeComposition() (+29 more)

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
Cohesion: 0.08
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

### Community 124 - "svc.rs"
Cohesion: 0.14
Nodes (4): run_service(), service_main(), SERVICE_NAME, SERVICE_TYPE

### Community 125 - "t"
Cohesion: 0.15
Nodes (15): addRefreshCallback(), coalesce(), createInstance(), findFirst(), findLast(), findLastMaxBy(), findLastMonotonous(), Fl() (+7 more)

### Community 126 - "Action"
Cohesion: 0.20
Nodes (10): Action, Get, Info, Inject, Lock, Ping, Set, Start (+2 more)

### Community 127 - "n"
Cohesion: 0.15
Nodes (14): Ba(), forEachDecorationAtCell(), h(), _handleColorEvent(), _handleSelectionChange(), Hs(), _innerWrite(), l() (+6 more)

### Community 128 - "createRow"
Cohesion: 0.40
Nodes (6): _addStyle(), _applyMinimumContrast(), createRow(), _getContrastCache(), _isCellInSelection(), qo()

### Community 130 - "_performSmoothScrolling"
Cohesion: 0.50
Nodes (5): _performSmoothScrolling(), setScrollDimensions(), setScrollPositionNow(), setScrollPositionSmooth(), _setState()

### Community 131 - "SharedRing"
Cohesion: 0.18
Nodes (4): Error, new_ring(), SharedRing, SLOT_ALIGN

### Community 132 - "plan_rules"
Cohesion: 0.24
Nodes (7): apply(), load_policy(), plan_rules(), Policy, policy_roundtrip(), RuleSpec, save_policy()

### Community 134 - ".parse"
Cohesion: 0.21
Nodes (8): add_rule(), apply_inner(), dns_block_excludes_loopback_and_upstream(), in_ranges(), Mode, Blacklist, Whitelist, plan_whitelist_and_blacklist()

### Community 135 - "i"
Cohesion: 0.05
Nodes (54): addOscHandler(), _batchedMemoryCleanup(), _cancelCallback(), _checkProposedApi(), clear(), clearSelection(), _deliver(), _deliverQueue() (+46 more)

### Community 137 - "scrollLeft"
Cohesion: 0.67
Nodes (3): scrollLeft(), tick(), _tick()

### Community 138 - "windowOptions"
Cohesion: 0.67
Nodes (3): setIconName(), setTitle(), windowOptions()

### Community 139 - "onmouseleave"
Cohesion: 0.25
Nodes (9): ensureVisibility(), _hide(), _onDragEnd(), _onDragStart(), onmouseleave(), onmouseover(), _reveal(), _scheduleHide() (+1 more)

### Community 140 - "MediaFrame"
Cohesion: 0.36
Nodes (4): decode_media(), encode_media(), Monitor, recv_media()

### Community 141 - "Host"
Cohesion: 0.27
Nodes (19): Host, block_internet(), clear_applied_state(), commit(), dispatch(), domain_and_app_validation(), edit_app(), edit_domain() (+11 more)

### Community 142 - "DnsShared"
Cohesion: 0.15
Nodes (13): answer(), dns_proxy_filters_allowed_and_denied(), dns_rcode_roundtrip(), DnsProxy, DnsShared, nxdomain(), qname(), query_for() (+5 more)

### Community 144 - "getNullCell"
Cohesion: 0.25
Nodes (11): Al(), fillViewportRows(), getBlankLine(), getNullCell(), ll(), _reflow(), _reflowLarger(), _reflowLargerAdjustViewport() (+3 more)

### Community 148 - "connections"
Cohesion: 0.29
Nodes (6): connections(), estats4(), process_path(), query_path(), tcp_table(), udp_table()

### Community 149 - "run_stand"
Cohesion: 0.33
Nodes (4): run_network_stand(), run_stand(), stand_is_local_system(), state()

### Community 156 - "_updateShouldBeVisible"
Cohesion: 0.40
Nodes (5): _applyVisibilitySetting(), setDomNode(), setShouldBeVisible(), setVisibility(), _updateShouldBeVisible()

### Community 157 - "domain_map"
Cohesion: 0.83
Nodes (4): domain_map(), domain_map_records_last_resolution(), domain_snapshot(), record_domain()

### Community 158 - "event"
Cohesion: 0.67
Nodes (3): addListener(), event(), _removeListener()

## Knowledge Gaps
- **52 isolated node(s):** `Automatic`, `Get`, `Info`, `Inject`, `Lock` (+47 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 785 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **45 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Action` connect `Action` to `constants.rs`, `service/src/lib.rs`, `cli/src/main.rs`, `FrameError`, `worker/src/lib.rs`, `ping.rs`, `network.rs`, `reconcile.rs`, `protocol/src/lib.rs`?**
  _High betweenness centrality (0.016) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `constructor()` (e.g. with `e()` and `i()`) actually correct?**
  _`constructor()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Automatic`, `Get`, `Info` to the rest of the system?**
  _52 weakly-connected nodes found - possible missing edges._
- **Should `constants.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.022988505747126436 - nodes in this community are weakly interconnected._
- **Why does `Module` connect `Module` to `constants.rs`, `service/src/lib.rs`, `cli/src/main.rs`, `FrameError`, `worker/src/lib.rs`, `ping.rs`, `reconcile.rs`, `protocol/src/lib.rs`?**
  _High betweenness centrality (0.012) - this node is a cross-community bridge._
- **Are the 11 inferred relationships involving `t()` (e.g. with `addRefreshCallback()` and `coalesce()`) actually correct?**
  _`t()` has 11 INFERRED edges - model-reasoned connections that need verification._
- **Should `transport/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12698412698412698 - nodes in this community are weakly interconnected._