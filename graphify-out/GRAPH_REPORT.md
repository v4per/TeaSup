# Graph Report - TeaSup  (2026-12-25)

## Corpus Check
- 81 files · ~104,291 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 15 file(s) not represented in the graph (top: .proto 8, (none) 2, .toml 2)

## Summary
- 2413 nodes · 4983 edges · 156 communities (114 shown, 42 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 177 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `cdf95024`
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
- MasterCore
- catalog.rs
- session.rs
- video/src/lib.rs
- network_recovery.rs
- error.rs
- tauri.conf.json
- teasup-common
- limits.rs
- default.json
- createCard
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
- s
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
- i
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
- _fireEventIfSelectionChanged
- onTouchEnd
- getWindowId
- resolve.rs
- _onPointerDown
- vi
- charAttributes
- _initAnimation
- _refreshDecorations
- keydown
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
- computeLeakingDisposables
- t
- Action
- _bindKeys
- createRow
- Ke
- _performSmoothScrolling
- reset
- plan_rules
- _refreshCanvasDimensions
- getDisposableData
- refresh
- scrollLeft
- windowOptions
- emit
- loadAddon
- Host
- DnsShared
- provideLinks
- resize
- open
- scrollLines
- accept

## God Nodes (most connected - your core abstractions)
1. `constructor()` - 187 edges
2. `t()` - 40 edges
3. `MasterCore` - 40 edges
4. `e()` - 38 edges
5. `AppState` - 34 edges
6. `Module` - 26 edges
7. `Host` - 24 edges
8. `i()` - 24 edges
9. `refresh()` - 23 edges
10. `commit()` - 21 edges

## Surprising Connections (you probably didn't know these)
- `hello_frame_carries_session_and_token()` --calls--> `hello_frame()`  [INFERRED]
  crates/worker/tests/worker.rs → crates/worker/src/lib.rs
- `Auth` --references--> `Master`  [INFERRED]
  crates/service/src/lib.rs → crates/service/src/auth.rs
- `Host` --references--> `Audit`  [INFERRED]
  crates/service/src/lib.rs → crates/service/src/audit.rs
- `spawn_server()` --calls--> `load_identities()`  [INFERRED]
  crates/service/tests/ping.rs → crates/service/src/lib.rs
- `relay()` --calls--> `encode()`  [INFERRED]
  crates/service/src/monitor.rs → crates/service/src/lib.rs

## Import Cycles
- 1-file cycle: `crates/capture/src/lib.rs -> crates/capture/src/lib.rs`
- 2-file cycle: `crates/video/src/ffmpeg.rs -> crates/video/src/lib.rs -> crates/video/src/ffmpeg.rs`

## Communities (156 total, 42 thin omitted)

### Community 0 - "constants.rs"
Cohesion: 0.02
Nodes (86): ANNOTATE, ATTACH, AUTH_OK, BLOCK_APP, BLOCK_DOMAIN, BLOCK_INTERNET, BROADCAST, CANCEL (+78 more)

### Community 1 - "transport/src/lib.rs"
Cohesion: 0.10
Nodes (17): connect(), echo_client(), echo_server_stream(), err(), key_der(), PinnedServerVerifier, provider(), read_frame() (+9 more)

### Community 2 - "capture/src/lib.rs"
Cohesion: 0.08
Nodes (5): DxgiCapturer, monitor_list_is_consistent(), MonitorInfo, monitors(), outputs()

### Community 3 - "crypto/src/lib.rs"
Cohesion: 0.13
Nodes (9): hex_encode(), Identity, pkcs8_ed25519(), PublicKey, Result, seed_roundtrip(), sign_verify_roundtrip(), tls_identity_generated() (+1 more)

### Community 4 - "discovery/src/lib.rs"
Cohesion: 0.14
Nodes (12): AgentAnnouncement, BROADCAST_MAGIC, BROADCAST_PORT, browse(), default_broadcast_addr(), discover_broadcast(), register(), SERVICE_TYPE (+4 more)

### Community 5 - "traffic.rs"
Cohesion: 0.06
Nodes (16): connections(), DEFAULT_TOP_N, estats4(), MAX_DOMAINS, MAX_HISTORY, MAX_INTERVAL_MS, MAX_TOP_N, MIN_INTERVAL_MS (+8 more)

### Community 6 - "worker/src/lib.rs"
Cohesion: 0.13
Nodes (9): pipe_name(), pipe_name_is_session_scoped(), hello_frame(), invalid(), read_token_from_stdin(), serve_stream(), WorkerConfig, main() (+1 more)

### Community 7 - "MasterCore"
Cohesion: 0.13
Nodes (9): default_catalog_path(), AgentEntry, CatalogEntry, discover_agents(), lock_input(), MasterCore, PingResult, start_capture() (+1 more)

### Community 8 - "catalog.rs"
Cohesion: 0.14
Nodes (18): addresses(), mac_bytes(), macs(), normalize_mac(), validate_address(), atomic_replace(), Catalog, CatalogEntry (+10 more)

### Community 9 - "session.rs"
Cohesion: 0.20
Nodes (9): OwnedHandle, spawn_in_session(), spawn_worker(), winlogon_pid(), winlogon_pid_is_session_scoped(), WinWorker, Worker, Tokio (+1 more)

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

### Community 18 - "createCard"
Cohesion: 0.27
Nodes (6): byId(), createCard(), execDialog, execStatus, refresh(), renderExecRows()

### Community 19 - "ipc/src/lib.rs"
Cohesion: 0.08
Nodes (7): accept(), client_pid(), connect_client(), create_server(), current_user_sid(), PIPE_FRAME_MAX, wide()

### Community 23 - "constructor"
Cohesion: 0.03
Nodes (63): addEncoding(), addProtocol(), _afterResize(), _arrowPointerDown(), bell(), ca(), carriageReturn(), _checkReadonlyOptions() (+55 more)

### Community 24 - "wol.rs"
Cohesion: 0.36
Nodes (7): select_broadcast(), InterfaceInfo, list_interfaces(), magic_packet(), packet_layout(), send_magic_packet(), list_interfaces()

### Community 25 - "secure_recovery_dir.rs"
Cohesion: 0.09
Nodes (8): descriptor_string(), FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, READ_CONTROL, REPARSE_POINT, SDDL, wide(), win_error()

### Community 26 - "cli/src/main.rs"
Cohesion: 0.17
Nodes (8): dispatch(), is_allowed(), allow_list_is_session_scoped(), dispatch_accepts_capture_start(), dispatch_handles_input_lock_commands_without_hooks(), dispatch_lists_monitors(), dispatch_rejects_host_module(), hello_frame_carries_session_and_token()

### Community 27 - "network.rs"
Cohesion: 0.05
Nodes (26): a_records(), Adapter, adapters(), CLSID_POLICY, CLSID_RULE, DISCOVERY_PORT, dns_block_excludes_loopback_and_upstream(), dns_block_remote() (+18 more)

### Community 28 - "settings.js"
Cohesion: 0.57
Nodes (6): addRow(), byId(), catalog, collectEntries(), load(), loadIfaces()

### Community 29 - "control.js"
Cohesion: 0.18
Nodes (18): byId(), ctx, flushMoves(), KEYMAP, lockInput(), lockLabel(), lockStateEl, queueMove() (+10 more)

### Community 30 - "reconcile.rs"
Cohesion: 0.14
Nodes (12): LockMode, Opaque, Transparent, clear_state(), Held, invalid_state_file_means_unlocked(), lock_without_session_keeps_state_and_reports_pending(), persisted_lock_is_restored_as_pending() (+4 more)

### Community 31 - "ControlInput"
Cohesion: 0.46
Nodes (6): ControlInput, Key, MouseButton, MouseMove, Wheel, send_input()

### Community 32 - "master/src/main.rs"
Cohesion: 0.11
Nodes (36): ExecRow, add_agent(), agent_addr(), apply_catalog(), AppState, control(), control_input(), ControlSlot (+28 more)

### Community 33 - "service/src/lib.rs"
Cohesion: 0.08
Nodes (23): master_ping_roundtrip(), Auth, decode(), denied(), dispatch(), encode(), input_dispatch(), listen() (+15 more)

### Community 35 - "cli/src/main.rs"
Cohesion: 0.24
Nodes (10): connect_agent(), flag(), flag_num(), flag_string(), load_or_create(), main(), request(), response_payload() (+2 more)

### Community 37 - "service/src/monitor.rs"
Cohesion: 0.13
Nodes (12): Active, active_slot(), ActiveGuard, call(), clear_active(), error_response(), is_interactive(), relay() (+4 more)

### Community 38 - "FrameError"
Cohesion: 0.13
Nodes (12): decode_frame(), encode_frame(), FrameError, Io, TooLarge, Truncated, read_frame(), teasup_common::Error (+4 more)

### Community 39 - "_register"
Cohesion: 0.13
Nodes (22): buffer(), _createArrow(), _createSlider(), e(), filter(), forEach(), map(), modifyColors() (+14 more)

### Community 40 - "ProtocolError"
Cohesion: 0.50
Nodes (4): Error, ProtocolError, Empty, TooLarge

### Community 41 - "clearSelection"
Cohesion: 0.07
Nodes (39): _addMouseDownListeners(), _askForLink(), _checkLinkProviderResult(), Ci(), _clearCurrentLink(), _convertViewportColToCharacterIndex(), _createLinkUnderlineEvent(), _dragScroll() (+31 more)

### Community 45 - "terminal.rs"
Cohesion: 0.05
Nodes (59): new_ring(), SharedRing, SLOT_ALIGN, hash_script(), Attach, attach(), close(), connect_stream() (+51 more)

### Community 46 - "Connection"
Cohesion: 0.10
Nodes (17): accept_terminal(), command(), Control, decode_media(), encode_media(), input_lock_state(), Monitor, parse_addr() (+9 more)

### Community 47 - "s"
Cohesion: 0.06
Nodes (43): fit(), proposeDimensions(), addListener(), Ba(), c(), clone(), create(), d() (+35 more)

### Community 48 - "lock.rs"
Cohesion: 0.21
Nodes (9): Active, lock(), run(), slot(), start(), state_text(), stop(), unlock() (+1 more)

### Community 50 - "a"
Cohesion: 0.18
Nodes (12): a(), el(), Fi(), Ga(), gt(), Jo(), Ni(), O (+4 more)

### Community 51 - "_getCyclicIndex"
Cohesion: 0.09
Nodes (24): addCodepointToCell(), Ce(), _createHyperlink(), _finishHyperlink(), get(), _getCurrentLinkId(), _getCyclicIndex(), getString() (+16 more)

### Community 52 - "resize"
Cohesion: 0.10
Nodes (23): Ao(), _cancelCallback(), clear(), digest(), dispose(), flush(), ho(), Ia() (+15 more)

### Community 53 - "_eraseAttrData"
Cohesion: 0.15
Nodes (20): backspace(), deleteChars(), deleteColumns(), deleteLines(), _eraseAttrData(), eraseChars(), _eraseInBufferLine(), eraseInDisplay() (+12 more)

### Community 54 - "worker/src/monitor.rs"
Cohesion: 0.18
Nodes (8): control_pump_emits_frames(), Mode, Control, Monitor, Options, parses_optional_monitor(), pump(), spawn()

### Community 55 - "error.rs"
Cohesion: 0.11
Nodes (15): load_toml(), parse_toml(), Error, Config, Crypto, Internal, InvalidInput, Io (+7 more)

### Community 56 - "_identifier"
Cohesion: 0.12
Nodes (16): addCsiHandler(), addDcsHandler(), addEscHandler(), bl(), Bs(), clearCsiHandler(), clearDcsHandler(), clearEscHandler() (+8 more)

### Community 57 - "ffmpeg.rs"
Cohesion: 0.16
Nodes (6): ffmpeg_probe(), FfmpegEncoder, Encoder, Profile, Control, Monitor

### Community 58 - "ping.rs"
Cohesion: 0.24
Nodes (12): TlsIdentity, allowed_masters_file_overrides_pinned_master(), input_ask(), network_mutation_is_disabled_for_privileged_master(), quic_service_ping_roundtrip(), spawn_server(), terminal_requires_privileged_master(), traffic_requires_privileged_master() (+4 more)

### Community 59 - "Module"
Cohesion: 0.12
Nodes (17): Module, Capture, Chat, Classroom, Clipboard, Demo, Desktop, Discovery (+9 more)

### Community 60 - "dispatch"
Cohesion: 0.23
Nodes (11): clear(), dispatch(), domain_map(), domain_map_records_last_resolution(), domain_snapshot(), history(), record_domain(), reply() (+3 more)

### Community 61 - "dpapi.rs"
Cohesion: 0.16
Nodes (7): dpapi_roundtrip(), protect(), unprotect(), Error, load_or_create_identity(), load_seed(), save_seed()

### Community 62 - "_handleOptionsChanged"
Cohesion: 0.13
Nodes (20): clearTextureAtlas(), _createSelectionElement(), _fireOnCanvasResize(), _fullRefresh(), handleBlur(), handleCharSizeChanged(), handleDevicePixelRatioChange(), handleFocus() (+12 more)

### Community 63 - "i"
Cohesion: 0.17
Nodes (13): addOscHandler(), _deliver(), _deliverQueue(), fire(), i(), input(), markAllDirty(), markRangeDirty() (+5 more)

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
Cohesion: 0.67
Nodes (6): Ea(), je(), ns(), Po(), Sa(), Ta()

### Community 72 - ".update"
Cohesion: 0.25
Nodes (8): Aggregator, conn(), estats_are_accumulated_as_deltas(), EstatsKey, now_ms(), RawConn, Shared, top_n_and_unmapped_sites()

### Community 73 - "SyntheticCapturer"
Cohesion: 0.18
Nodes (5): Capturer, desktop_dxgi(), every_monitor_is_capturable(), synthetic_capture_changes_frames(), SyntheticCapturer

### Community 74 - "SecureRecoveryDir"
Cohesion: 0.25
Nodes (4): recover_after_failure(), lifecycle_lock_excludes_other_owner_until_released(), lock_lifecycle_at(), SecureRecoveryDir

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

### Community 81 - "_fireEventIfSelectionChanged"
Cohesion: 0.33
Nodes (6): _areCoordsInSelection(), _fireEventIfSelectionChanged(), _fireOnSelectionChange(), isCellInSelection(), _isClickInSelection(), rightClickSelect()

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

### Community 88 - "_initAnimation"
Cohesion: 0.29
Nodes (7): Aa(), acceptScrollDimensions(), as(), _initAnimation(), _initAnimations(), ka(), La()

### Community 90 - "_refreshDecorations"
Cohesion: 0.25
Nodes (9): _createElement(), _doRefreshDecorations(), _queueRefresh(), _refreshDecorations(), _refreshStyle(), _refreshXPosition(), _renderColorZone(), _renderDecoration() (+1 more)

### Community 91 - "keydown"
Cohesion: 0.20
Nodes (11): compositionend(), _finalizeComposition(), _handleAnyTextareaChanges(), _handleTextAreaFocus(), Il(), _isThirdLevelShift(), keydown(), _keyPress() (+3 more)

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

### Community 124 - "computeLeakingDisposables"
Cohesion: 0.40
Nodes (4): co(), computeLeakingDisposables(), r(), no()

### Community 125 - "t"
Cohesion: 0.15
Nodes (15): addRefreshCallback(), coalesce(), createInstance(), findFirst(), findLast(), findLastMaxBy(), findLastMonotonous(), Fl() (+7 more)

### Community 126 - "Action"
Cohesion: 0.20
Nodes (10): Action, Get, Info, Inject, Lock, Ping, Set, Start (+2 more)

### Community 127 - "_bindKeys"
Cohesion: 0.20
Nodes (10): _bindKeys(), bindMouse(), cancel(), cancelAndSet(), focus(), _inputEvent(), _keyUp(), onRender() (+2 more)

### Community 128 - "createRow"
Cohesion: 0.40
Nodes (6): _addStyle(), _applyMinimumContrast(), createRow(), _getContrastCache(), _isCellInSelection(), qo()

### Community 130 - "_performSmoothScrolling"
Cohesion: 0.50
Nodes (5): _performSmoothScrolling(), setScrollDimensions(), setScrollPositionNow(), setScrollPositionSmooth(), _setState()

### Community 131 - "reset"
Cohesion: 0.40
Nodes (5): oi(), prevStop(), reset(), setupTabStops(), start()

### Community 132 - "plan_rules"
Cohesion: 0.15
Nodes (13): add_rule(), apply(), apply_inner(), load_policy(), Mode, Blacklist, Whitelist, plan_rules() (+5 more)

### Community 133 - "_refreshCanvasDimensions"
Cohesion: 0.50
Nodes (4): _refreshCanvasDimensions(), _refreshColorZonePadding(), _refreshDrawConstants(), _refreshDrawHeightConstants()

### Community 134 - "getDisposableData"
Cohesion: 0.33
Nodes (6): getDisposableData(), getRootParent(), getTrackedDisposables(), markAsSingleton(), setParent(), trackDisposable()

### Community 135 - "refresh"
Cohesion: 0.15
Nodes (16): _checkProposedApi(), clearSelection(), deregisterCharacterJoiner(), disable(), _handleBufferActivate(), handleTrim(), _handleTrim(), markers() (+8 more)

### Community 137 - "scrollLeft"
Cohesion: 0.67
Nodes (3): scrollLeft(), tick(), _tick()

### Community 138 - "windowOptions"
Cohesion: 0.67
Nodes (3): setIconName(), setTitle(), windowOptions()

### Community 141 - "Host"
Cohesion: 0.22
Nodes (20): Host, run_network_stand(), block_internet(), clear_applied_state(), commit(), dispatch(), edit_app(), edit_domain() (+12 more)

### Community 142 - "DnsShared"
Cohesion: 0.15
Nodes (13): answer(), dns_proxy_filters_allowed_and_denied(), dns_rcode_roundtrip(), DnsProxy, DnsShared, nxdomain(), qname(), query_for() (+5 more)

### Community 144 - "resize"
Cohesion: 0.11
Nodes (23): Al(), _batchedMemoryCleanup(), Cn(), fillViewportRows(), getBlankLine(), _getCorrectBufferLength(), getNullCell(), hasSelection() (+15 more)

### Community 148 - "open"
Cohesion: 0.29
Nodes (7): _createRenderer(), _handleScreenReaderModeOptionChange(), _handleTextAreaBlur(), onCursorMove(), onResize(), open(), _syncTextArea()

### Community 149 - "scrollLines"
Cohesion: 0.38
Nodes (7): registerMarker(), scrollLines(), scrollPages(), scrollToLine(), scrollToTop(), select(), _verifyIntegers()

### Community 150 - "accept"
Cohesion: 0.40
Nodes (5): accept(), acceptStandardWheelEvent(), _computeScore(), _isAlmostInt(), mo()

## Knowledge Gaps
- **52 isolated node(s):** `Transparent`, `Opaque`, `Blacklist`, `Whitelist`, `Automatic` (+47 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 780 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **42 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Action` connect `Action` to `constants.rs`, `service/src/lib.rs`, `cli/src/main.rs`, `cli/src/main.rs`, `traffic.rs`, `FrameError`, `worker/src/lib.rs`, `ping.rs`, `network.rs`, `reconcile.rs`, `protocol/src/lib.rs`?**
  _High betweenness centrality (0.016) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `constructor()` (e.g. with `e()` and `i()`) actually correct?**
  _`constructor()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Transparent`, `Opaque`, `Blacklist` to the rest of the system?**
  _52 weakly-connected nodes found - possible missing edges._
- **Should `constants.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.022988505747126436 - nodes in this community are weakly interconnected._
- **Why does `MasterCore` connect `MasterCore` to `master/src/main.rs`, `crypto/src/lib.rs`, `catalog.rs`, `Connection`, `ping.rs`?**
  _High betweenness centrality (0.010) - this node is a cross-community bridge._
- **Are the 11 inferred relationships involving `t()` (e.g. with `addRefreshCallback()` and `coalesce()`) actually correct?**
  _`t()` has 11 INFERRED edges - model-reasoned connections that need verification._
- **Should `transport/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10256410256410256 - nodes in this community are weakly interconnected._