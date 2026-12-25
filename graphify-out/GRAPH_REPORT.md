# Graph Report - TeaSup  (2026-12-25)

## Corpus Check
- 76 files · ~89,809 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: .proto 6, (none) 2, .toml 2)

## Summary
- 2090 nodes · 4234 edges · 143 communities (105 shown, 38 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 157 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `f79c0e92`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- constants.rs
- transport/src/lib.rs
- capture/src/lib.rs
- crypto/src/lib.rs
- discovery/src/lib.rs
- reconcile.rs
- ipc.rs
- MasterCore
- catalog.rs
- session.rs
- video/src/lib.rs
- service/src/monitor.rs
- error.rs
- tauri.conf.json
- teasup-common
- limits.rs
- default.json
- createCard
- ipc/src/lib.rs
- constructor
- master-core/src/lib.rs
- algs
- cli/src/main.rs
- IpcFrame
- settings.js
- control.js
- refresh
- ControlInput
- master/src/main.rs
- service/src/lib.rs
- cli/src/main.rs
- protocol/src/lib.rs
- t
- ProtocolError
- handleMouseDown
- terminal.rs
- Connection
- r
- ping.rs
- render
- a
- _getCyclicIndex
- getNullCell
- _eraseAttrData
- worker/src/monitor.rs
- error.rs
- SharedRing
- ffmpeg.rs
- open
- Module
- clear
- _identifier
- _handleOptionsChanged
- onmouseleave
- setCell
- auth.rs
- input.rs
- resize
- delete
- _setCursor
- terminal.js
- ns
- s
- SyntheticCapturer
- Action
- _onPointerDown
- _moveCursor
- _refreshCanvasDimensions
- _createAccessibilityTreeNode
- i
- _log
- Ke
- onTouchEnd
- getWindowId
- resolve.rs
- createRow
- vi
- charAttributes
- clearSelection
- _performSmoothScrolling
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
- _initAnimation
- t
- DxgiCapturer
- keydown
- _initGlobal
- h
- _updateShouldBeVisible
- n
- o
- windowOptions
- getRootParent
- accept
- computeLeakingDisposables
- reset
- emit
- registerDecoration

## God Nodes (most connected - your core abstractions)
1. `constructor()` - 187 edges
2. `MasterCore` - 41 edges
3. `t()` - 40 edges
4. `e()` - 38 edges
5. `AppState` - 34 edges
6. `Module` - 25 edges
7. `i()` - 24 edges
8. `refresh()` - 23 edges
9. `_register()` - 20 edges
10. `Identity` - 20 edges

## Surprising Connections (you probably didn't know these)
- `master_ping_roundtrip()` --calls--> `server_endpoint()`  [INFERRED]
  crates/master-core/tests/master.rs → crates/transport/src/lib.rs
- `Host` --references--> `Audit`  [INFERRED]
  crates/service/src/lib.rs → crates/service/src/audit.rs
- `Held` --references--> `Worker`  [INFERRED]
  crates/service/src/reconcile.rs → crates/service/src/session.rs
- `input_dispatch()` --references--> `Reconcile`  [INFERRED]
  crates/service/src/lib.rs → crates/service/src/reconcile.rs
- `serve_connection()` --references--> `Reconcile`  [INFERRED]
  crates/service/src/lib.rs → crates/service/src/reconcile.rs

## Import Cycles
- 1-file cycle: `crates/capture/src/lib.rs -> crates/capture/src/lib.rs`
- 2-file cycle: `crates/video/src/ffmpeg.rs -> crates/video/src/lib.rs -> crates/video/src/ffmpeg.rs`

## Communities (143 total, 38 thin omitted)

### Community 0 - "constants.rs"
Cohesion: 0.02
Nodes (86): ANNOTATE, ATTACH, AUTH_OK, BLOCK_APP, BLOCK_DOMAIN, BLOCK_INTERNET, BROADCAST, CANCEL (+78 more)

### Community 1 - "transport/src/lib.rs"
Cohesion: 0.10
Nodes (17): connect(), echo_client(), echo_server_stream(), err(), key_der(), PinnedServerVerifier, provider(), read_frame() (+9 more)

### Community 2 - "capture/src/lib.rs"
Cohesion: 0.09
Nodes (4): monitor_list_is_consistent(), MonitorInfo, monitors(), outputs()

### Community 3 - "crypto/src/lib.rs"
Cohesion: 0.06
Nodes (18): dpapi_roundtrip(), protect(), unprotect(), Error, hex_encode(), Identity, pkcs8_ed25519(), PublicKey (+10 more)

### Community 4 - "discovery/src/lib.rs"
Cohesion: 0.14
Nodes (12): AgentAnnouncement, BROADCAST_MAGIC, BROADCAST_PORT, browse(), default_broadcast_addr(), discover_broadcast(), register(), SERVICE_TYPE (+4 more)

### Community 5 - "reconcile.rs"
Cohesion: 0.06
Nodes (25): LockMode, Opaque, Transparent, clear_state(), Held, invalid_state_file_means_unlocked(), lock_without_session_keeps_state_and_reports_pending(), persisted_lock_is_restored_as_pending() (+17 more)

### Community 7 - "MasterCore"
Cohesion: 0.17
Nodes (7): ConnectionSettings, default_catalog_path(), AgentEntry, CatalogEntry, discover_agents(), MasterCore, WolResult

### Community 8 - "catalog.rs"
Cohesion: 0.15
Nodes (17): addresses(), mac_bytes(), macs(), normalize_mac(), validate_address(), atomic_replace(), Catalog, CatalogEntry (+9 more)

### Community 9 - "session.rs"
Cohesion: 0.20
Nodes (9): OwnedHandle, spawn_in_session(), spawn_worker(), winlogon_pid(), winlogon_pid_is_session_scoped(), WinWorker, Worker, Tokio (+1 more)

### Community 10 - "video/src/lib.rs"
Cohesion: 0.21
Nodes (9): bgra_to_rgb(), BgraFrame, Decoder, downscale_bgra(), jpeg_roundtrip_keeps_dimensions(), JpegDecoder, JpegEncoder, monitor_profile_downscales() (+1 more)

### Community 11 - "service/src/monitor.rs"
Cohesion: 0.15
Nodes (12): Active, active_slot(), ActiveGuard, call(), clear_active(), error_response(), is_interactive(), relay() (+4 more)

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

### Community 24 - "master-core/src/lib.rs"
Cohesion: 0.17
Nodes (10): decode_media(), encode_media(), recv_media(), select_broadcast(), InterfaceInfo, list_interfaces(), magic_packet(), packet_layout() (+2 more)

### Community 26 - "cli/src/main.rs"
Cohesion: 0.13
Nodes (15): dispatch(), hello_frame(), invalid(), is_allowed(), read_token_from_stdin(), serve_stream(), WorkerConfig, main() (+7 more)

### Community 27 - "IpcFrame"
Cohesion: 0.33
Nodes (7): decode_ipc(), encode_ipc(), recv_frame(), recv_output(), send_frame(), ipc_frame_codec_roundtrip(), ipc_pipe_roundtrip()

### Community 28 - "settings.js"
Cohesion: 0.57
Nodes (6): addRow(), byId(), catalog, collectEntries(), load(), loadIfaces()

### Community 29 - "control.js"
Cohesion: 0.18
Nodes (18): byId(), ctx, flushMoves(), KEYMAP, lockInput(), lockLabel(), lockStateEl, queueMove() (+10 more)

### Community 30 - "refresh"
Cohesion: 0.18
Nodes (15): _checkProposedApi(), deregisterCharacterJoiner(), _handleTextAreaBlur(), markers(), refresh(), _refresh(), registerCharacterJoiner(), registerMarker() (+7 more)

### Community 31 - "ControlInput"
Cohesion: 0.46
Nodes (6): ControlInput, Key, MouseButton, MouseMove, Wheel, send_input()

### Community 32 - "master/src/main.rs"
Cohesion: 0.11
Nodes (36): ExecRow, add_agent(), agent_addr(), apply_catalog(), AppState, control(), control_input(), ControlSlot (+28 more)

### Community 33 - "service/src/lib.rs"
Cohesion: 0.15
Nodes (15): master_ping_roundtrip(), decode(), denied(), dispatch(), encode(), Host, input_dispatch(), listen() (+7 more)

### Community 35 - "cli/src/main.rs"
Cohesion: 0.27
Nodes (10): connect_agent(), flag(), flag_num(), flag_string(), load_or_create(), main(), request(), response_payload() (+2 more)

### Community 37 - "protocol/src/lib.rs"
Cohesion: 0.13
Nodes (12): decode_frame(), encode_frame(), FrameError, Io, TooLarge, Truncated, read_frame(), teasup_common::Error (+4 more)

### Community 39 - "t"
Cohesion: 0.11
Nodes (24): buffer(), _createArrow(), _createSlider(), e(), filter(), forEach(), loadAddon(), map() (+16 more)

### Community 40 - "ProtocolError"
Cohesion: 0.50
Nodes (4): Error, ProtocolError, Empty, TooLarge

### Community 41 - "handleMouseDown"
Cohesion: 0.06
Nodes (47): _addMouseDownListeners(), _areCoordsInSelection(), _askForLink(), _checkLinkProviderResult(), Ci(), _clearCurrentLink(), _convertViewportColToCharacterIndex(), _createLinkUnderlineEvent() (+39 more)

### Community 45 - "terminal.rs"
Cohesion: 0.06
Nodes (56): hash_script(), Attach, attach(), close(), connect_stream(), conpty_shell_roundtrip(), create_shell(), DEFAULT_COLS (+48 more)

### Community 46 - "Connection"
Cohesion: 0.10
Nodes (17): accept_terminal(), command(), Control, input_lock_state(), lock_input(), Monitor, parse_addr(), PingResult (+9 more)

### Community 47 - "r"
Cohesion: 0.16
Nodes (16): c(), d(), fr(), k(), Kn(), _logSlowResolvingAsync(), m(), p() (+8 more)

### Community 48 - "ping.rs"
Cohesion: 0.22
Nodes (9): TlsIdentity, allowed_masters_file_overrides_pinned_master(), input_ask(), quic_service_ping_roundtrip(), spawn_server(), terminal_requires_privileged_master(), unknown_master_key_gets_auth_denied(), authenticate() (+1 more)

### Community 49 - "render"
Cohesion: 0.14
Nodes (16): delegateScrollFromMouseWheelEvent(), onDidScroll(), _onDidScroll(), _onElementScrollPosition(), _onElementScrollSize(), _onElementSize(), _onMouseWheel(), render() (+8 more)

### Community 50 - "a"
Cohesion: 0.18
Nodes (12): a(), el(), Fi(), Ga(), gt(), Jo(), Ni(), O (+4 more)

### Community 51 - "_getCyclicIndex"
Cohesion: 0.09
Nodes (24): addCodepointToCell(), Ce(), _createHyperlink(), _finishHyperlink(), get(), _getCurrentLinkId(), _getCyclicIndex(), getString() (+16 more)

### Community 52 - "getNullCell"
Cohesion: 0.20
Nodes (14): Al(), _batchedMemoryCleanup(), fillViewportRows(), getBlankLine(), _getCorrectBufferLength(), getNullCell(), ll(), _reflow() (+6 more)

### Community 53 - "_eraseAttrData"
Cohesion: 0.13
Nodes (23): backspace(), deleteChars(), deleteColumns(), deleteLines(), _eraseAttrData(), eraseChars(), _eraseInBufferLine(), eraseInDisplay() (+15 more)

### Community 54 - "worker/src/monitor.rs"
Cohesion: 0.18
Nodes (8): control_pump_emits_frames(), Mode, Control, Monitor, Options, parses_optional_monitor(), pump(), spawn()

### Community 55 - "error.rs"
Cohesion: 0.12
Nodes (14): load_toml(), parse_toml(), Error, Config, Crypto, Internal, InvalidInput, Io (+6 more)

### Community 56 - "SharedRing"
Cohesion: 0.20
Nodes (3): new_ring(), SharedRing, SLOT_ALIGN

### Community 57 - "ffmpeg.rs"
Cohesion: 0.16
Nodes (6): ffmpeg_probe(), FfmpegEncoder, Encoder, Profile, Control, Monitor

### Community 58 - "open"
Cohesion: 0.18
Nodes (11): bindMouse(), _createRenderer(), focus(), _handleScreenReaderModeOptionChange(), _keyUp(), onCursorMove(), onResize(), open() (+3 more)

### Community 59 - "Module"
Cohesion: 0.12
Nodes (17): Module, Capture, Chat, Classroom, Clipboard, Demo, Desktop, Discovery (+9 more)

### Community 60 - "clear"
Cohesion: 0.24
Nodes (10): _cancelCallback(), clear(), dispose(), flush(), ho(), isMonitoring(), Ne(), setFont() (+2 more)

### Community 61 - "_identifier"
Cohesion: 0.12
Nodes (16): addCsiHandler(), addDcsHandler(), addEscHandler(), bl(), Bs(), clearCsiHandler(), clearDcsHandler(), clearEscHandler() (+8 more)

### Community 62 - "_handleOptionsChanged"
Cohesion: 0.13
Nodes (20): clearTextureAtlas(), _createSelectionElement(), _fireOnCanvasResize(), _fullRefresh(), handleBlur(), handleCharSizeChanged(), handleDevicePixelRatioChange(), handleFocus() (+12 more)

### Community 63 - "onmouseleave"
Cohesion: 0.25
Nodes (9): ensureVisibility(), _hide(), _onDragEnd(), _onDragStart(), onmouseleave(), onmouseover(), _reveal(), _scheduleHide() (+1 more)

### Community 64 - "setCell"
Cohesion: 0.21
Nodes (14): deleteCells(), fill(), getAsCharData(), getChars(), getCode(), getWidth(), hasContent(), insertCells() (+6 more)

### Community 65 - "auth.rs"
Cohesion: 0.31
Nodes (9): empty_list_falls_back_to_pinned(), file_with_no_entries_is_an_error(), is_allowed(), is_privileged(), load_allowed(), Master, masters(), privilege_is_explicit_in_the_allow_list() (+1 more)

### Community 66 - "input.rs"
Cohesion: 0.27
Nodes (6): decode(), decodes_events_and_rejects_empty(), inject(), maps_events_to_send_input_flags(), roundtrip(), to_input()

### Community 67 - "resize"
Cohesion: 0.11
Nodes (21): Ao(), digest(), end(), enqueue(), hook(), Ia(), is(), It() (+13 more)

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

### Community 72 - "s"
Cohesion: 0.20
Nodes (10): clone(), create(), fromArray(), fromCharData(), fromError(), s(), vt(), withScrollDimensions() (+2 more)

### Community 73 - "SyntheticCapturer"
Cohesion: 0.25
Nodes (4): Capturer, desktop_dxgi(), synthetic_capture_changes_frames(), SyntheticCapturer

### Community 74 - "Action"
Cohesion: 0.20
Nodes (10): Action, Get, Info, Inject, Lock, Ping, Set, Start (+2 more)

### Community 75 - "_onPointerDown"
Cohesion: 0.27
Nodes (10): delegatePointerDown(), _domNodePointerDown(), Fo(), _onPointerDown(), _pointerDownRelativePosition(), _setDesiredScrollPositionNow(), _sliderOrthogonalPointerPosition(), _sliderPointerDown() (+2 more)

### Community 76 - "_moveCursor"
Cohesion: 0.22
Nodes (9): cursorBackward(), cursorDown(), cursorForward(), cursorNextLine(), cursorPrecedingLine(), cursorUp(), hPositionRelative(), _moveCursor() (+1 more)

### Community 77 - "_refreshCanvasDimensions"
Cohesion: 0.17
Nodes (13): _createElement(), _doRefreshDecorations(), _queueRefresh(), _refreshCanvasDimensions(), _refreshColorZonePadding(), _refreshDecorations(), _refreshDrawConstants(), _refreshDrawHeightConstants() (+5 more)

### Community 78 - "_createAccessibilityTreeNode"
Cohesion: 0.29
Nodes (8): _alignRowWidth(), _announceCharacters(), _createAccessibilityTreeNode(), _handleBoundaryFocus(), _handleResize(), _refreshRowDimensions(), _refreshRowsDimensions(), _renderRows()

### Community 79 - "i"
Cohesion: 0.14
Nodes (15): addOscHandler(), _deliver(), _deliverQueue(), fire(), i(), _innerWrite(), input(), l() (+7 more)

### Community 80 - "_log"
Cohesion: 0.29
Nodes (7): debug(), error(), _evalLazyOptionalParams(), info(), _log(), trace(), warn()

### Community 82 - "onTouchEnd"
Cohesion: 0.48
Nodes (7): dispatchEvent(), inertia(), newGestureEvent(), onTouchEnd(), onTouchMove(), onTouchStart(), Se()

### Community 83 - "getWindowId"
Cohesion: 0.38
Nodes (7): getWindowId(), getZoomFactor(), getZoomLevel(), isFullscreen(), setFullscreen(), setZoomFactor(), setZoomLevel()

### Community 84 - "resolve.rs"
Cohesion: 0.48
Nodes (4): invalid_name_fails(), resolve_endpoint(), resolves_ipv4_literal(), resolves_localhost_name()

### Community 85 - "createRow"
Cohesion: 0.40
Nodes (6): _addStyle(), _applyMinimumContrast(), createRow(), _getContrastCache(), _isCellInSelection(), qo()

### Community 86 - "vi"
Cohesion: 0.40
Nodes (5): add(), clearAndLeak(), deleteAndLeak(), value(), vi()

### Community 87 - "charAttributes"
Cohesion: 0.40
Nodes (5): charAttributes(), _extractColor(), _processSGR0(), _processUnderline(), _updateAttrColor()

### Community 88 - "clearSelection"
Cohesion: 0.40
Nodes (5): clearSelection(), disable(), _handleBufferActivate(), handleTrim(), _handleTrim()

### Community 90 - "_performSmoothScrolling"
Cohesion: 0.50
Nodes (5): _performSmoothScrolling(), setScrollDimensions(), setScrollPositionNow(), setScrollPositionSmooth(), _setState()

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
Cohesion: 0.14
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

### Community 123 - "_initAnimation"
Cohesion: 0.29
Nodes (7): Aa(), acceptScrollDimensions(), as(), _initAnimation(), _initAnimations(), ka(), La()

### Community 125 - "t"
Cohesion: 0.13
Nodes (17): addRefreshCallback(), coalesce(), _createDeadline(), createInstance(), findFirst(), findLast(), findLastMaxBy(), findLastMonotonous() (+9 more)

### Community 127 - "keydown"
Cohesion: 0.15
Nodes (16): _bindKeys(), cancel(), cancelAndSet(), compositionend(), _finalizeComposition(), _handleAnyTextareaChanges(), _handleTextAreaFocus(), Il() (+8 more)

### Community 128 - "_initGlobal"
Cohesion: 0.25
Nodes (9): Cn(), hasSelection(), _initGlobal(), kl(), Mn(), paste(), Pn(), qs() (+1 more)

### Community 129 - "h"
Cohesion: 0.40
Nodes (3): fit(), proposeDimensions(), h()

### Community 130 - "_updateShouldBeVisible"
Cohesion: 0.40
Nodes (5): _applyVisibilitySetting(), setDomNode(), setShouldBeVisible(), setVisibility(), _updateShouldBeVisible()

### Community 131 - "n"
Cohesion: 0.33
Nodes (6): addListener(), event(), forEachDecorationAtCell(), n(), _removeListener(), writeSync()

### Community 132 - "o"
Cohesion: 0.29
Nodes (7): Ba(), _handleColorEvent(), _handleSelectionChange(), Hs(), ml(), o(), Oa()

### Community 133 - "windowOptions"
Cohesion: 0.67
Nodes (3): setIconName(), setTitle(), windowOptions()

### Community 134 - "getRootParent"
Cohesion: 0.33
Nodes (6): getDisposableData(), getRootParent(), getTrackedDisposables(), markAsSingleton(), setParent(), trackDisposable()

### Community 135 - "accept"
Cohesion: 0.40
Nodes (5): accept(), acceptStandardWheelEvent(), _computeScore(), _isAlmostInt(), mo()

### Community 137 - "computeLeakingDisposables"
Cohesion: 0.40
Nodes (4): co(), computeLeakingDisposables(), r(), no()

### Community 138 - "reset"
Cohesion: 0.40
Nodes (5): oi(), prevStop(), reset(), setupTabStops(), start()

## Knowledge Gaps
- **49 isolated node(s):** `System`, `Capture`, `Input`, `Clipboard`, `Terminal` (+44 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 686 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **38 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Action` connect `Action` to `constants.rs`, `service/src/lib.rs`, `cli/src/main.rs`, `protocol/src/lib.rs`, `reconcile.rs`, `ping.rs`, `cli/src/main.rs`, `protocol/src/lib.rs`?**
  _High betweenness centrality (0.013) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `constructor()` (e.g. with `e()` and `i()`) actually correct?**
  _`constructor()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `System`, `Capture`, `Input` to the rest of the system?**
  _49 weakly-connected nodes found - possible missing edges._
- **Should `constants.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.022988505747126436 - nodes in this community are weakly interconnected._
- **Why does `Module` connect `Module` to `constants.rs`, `service/src/lib.rs`, `cli/src/main.rs`, `protocol/src/lib.rs`, `reconcile.rs`, `ping.rs`, `cli/src/main.rs`, `protocol/src/lib.rs`?**
  _High betweenness centrality (0.009) - this node is a cross-community bridge._
- **Are the 11 inferred relationships involving `t()` (e.g. with `addRefreshCallback()` and `coalesce()`) actually correct?**
  _`t()` has 11 INFERRED edges - model-reasoned connections that need verification._
- **Should `transport/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10256410256410256 - nodes in this community are weakly interconnected._