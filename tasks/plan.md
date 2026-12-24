# Implementation Plan: TeaSup — V1 (Next-Gen Veyon)

Source spec: `spec/SPEC-teasup-v1.md` (capability map: `spec/capability-map.md`)

## Overview

Строим систему управления компьютерным классом Windows 10/11 x64 на Rust workspace: привилегированная служба `teasup-service` (Session 0, SYSTEM: QUIC/TLS 1.3, auth, host-модули, менеджер сессий) + сессионный `teasup-worker` (Session N: DXGI-видео, ввод, чат, демо и др.), мастер на Tauri 2/React + WebCodecs, CLI. Вся сеть — QUIC/TLS 1.3 с Ed25519 pinning; без RFB и без драйверов ядра.

Реализуем по вертикальным срезам: сначала каркас/аутентификация/обнаружение, затем мониторинг и управление, затем P1-педагогические модули.

## Architecture Decisions

- **Rust workspace**, `crates/*` + `crates/modules/*`; зависимости вниз (см. `TeaSup_Architecture.md` §4.1).
- **QUIC (`quinn`) + TLS 1.3** на UDP 11100; mTLS-эквивалент через self-signed Ed25519 + pinning; `auth.hello`.
- **Потоки:** `control` (Envelope), `media/<id>`, `terminal/<id>`, `files/<transfer_id>`; QUIC datagrams опционально.
- **IPC service↔worker:** named pipe (`\\.\pipe\teasup-worker-<sid>-<nonce>`, SDDL SYSTEM+Admins) + shared-memory ring для медиа; токен через stdin.
- **Хост-модули** (terminal, usb, firewall, traffic, power) — в service (SYSTEM); **сессионные** (capture, input, clipboard, chat, demo, classroom, desktop, files-fs, windows) — в worker.
- **Proto** (`prost`) — единый контракт; `Envelope`, `IpcFrame`, `MediaFrame`, `FileChunk`.
- **Frames/лимиты:** control ≤ 256 КиБ, media/files chunk ≤ 4 МиБ, clipboard ≤ 10 МиБ.
- **Безопасность:** `safeJoin`, SHA-256, allow-list модулей, audit, `state.json` reconciliation, WHITELIST (default-deny) с подтверждением пустого allow-list.

## Task List

### Phase 1: Foundation (каркас, протокол, crypto, transport, ipc)
- [ ] Task 1: Workspace и toolchain (Cargo.toml, rust-toolchain.toml, crates skeleton, fmt/clippy).
- [ ] Task 2: `common` + `crypto` (config, ids, limits, Ed25519/rcgen/pinning/DPAPI).
- [ ] Task 3: `protocol` (proto + prost build, Envelope/IpcFrame/MediaFrame/FileChunk, codec).
- [ ] Task 4: `transport` (quinn endpoint, TLS 1.3, pinned verifiers, connection registry, streams).
- [ ] Task 5: `ipc` (named pipe server/client, SDDL ACL, IpcFrame codec, shared-memory ring).
### Checkpoint: Foundation — `cargo test --workspace`, clippy/fmt clean; QUIC handshake+IPC unit tests.

### Phase 2: Service/Worker/Master skeleton + discovery
- [ ] Task 6: `service` skeleton (windows-service, config, key gen, QUIC listen, `system.ping`).
- [ ] Task 7: `worker` skeleton (launch by session, stdin token, `ipc.hello`, `ModuleManager`).
- [ ] Task 8: `master-core`+`master` (Tauri shell, connect by IP, `ping` UI) + `cli ping`.
- [ ] Task 9: `discovery` (mDNS `_teasup._udp.local`, UDP broadcast 11300; AgentRegistry; pinning TOFU/CLI).
### Checkpoint: skeleton — service ping via QUIC; worker IPC echo; 13 agents discovered; SCM recovery.

### Дополнение к Phase 2: Конфигуратор (открыто)

- [ ] Task 9a: `configurator` — отдельное окно настроек, постоянный каталог ПК и обновление карточек Master. Использовать стабильные идентификаторы для будущей T25.
- [ ] Task 9b: после T9a — подключение по IP/имени без порта, согласование с discovery и Wake-on-LAN на стороне Master. Не зависит от T24.

**Приёмка в LAN:** сохранить два ПК (один по IP, второй по имени), перезапустить Master, проверить подключение к обоим. Выключить ПК с настроенным WoL и включить из Master. Проверить результат для группы, в которой у одного ПК нет MAC.


### Phase 3: Video monitor
- [ ] Task 10: `capture` DXGI (monitors, ACCESS_LOST recovery, BGRA→NV12/I420).
- [ ] Task 11: `video` encoder (FFmpeg H.264 SW + HW autodetect, profiles).
- [ ] Task 12: media path (worker→IPC→service→QUIC `media/<id>`; master demux; WebCodecs grid).
### Checkpoint: monitor — 13 thumbnails 2–5 fps; recovery after resolution change.

### Phase 4: Remote control + input lock
- [ ] Task 13: CONTROL stream + `input.inject` (SendInput, coordinate mapping).
- [ ] Task 14: `mod-input` lock (LL hooks transparent/opaque, injected-event pass-through, reconciliation).
### Checkpoint: control + lock — full remote control; physical input blocked, teacher input passes; kill worker restores lock.

### Phase 5: P1 modules (critical for lessons)
- [ ] Task 15: `terminal` (ConPTY SYSTEM, open/write/resize/close, exec + result table, xterm.js).
- [ ] Task 16: `net-control` (firewall block, filter mode BLACKLIST|WHITELIST for domains+apps, DNS proxy, block_domain/app).
- [ ] Task 17: `traffic` (ETW + socket→PID + DNS cache; watch/snapshot; master «Трафик» panel).
- [ ] Task 18: `files` (QUIC `files/<id>`, worker FS, safeJoin, SHA-256, conflict policy, collect sort, locked).
- [ ] Task 19: `classroom` (register prompt/submit, display name everywhere, help_request/clear).
- [ ] Task 20: `desktop` (launch_app presets, open_url, cobrowse_apply + WHITELIST link).
- [ ] Task 21: `windows` (foreground_changed, icon cache, list, close/kill).
- [ ] Task 22: `demo` Exhibit (Student→Master relay→Students, switch/pause) + annotations overlay.
- [ ] Task 23: `clipboard` (sync text/PNG in CONTROL, set_blocked list + EmptyClipboard, recovery).
- [ ] Task 24: `power-session` (reboot/power_off/logoff/lock_workstation).
- [ ] Task 25: `layout-groups` (Room Layout 2D + groups in master UI).
### Checkpoint: P1 — all acceptance criteria of SPEC §10 (P1 rows) verified on 13-PC stand.

### Phase 6: P2 (deferred, after V1)
- [ ] `usb`, `chat`, basic demo Master→Students, `recorder`, installer/signing, tests/quizzes one-liner.

## Risks and Mitigations
| Risk | Impact | Mitigation |
|---|---|---|
| QUIC/UDP фильтруется в сети | High | TCP+TLS control fallback (не V1); тест на стенде; discovery диагностика |
| DXGI/ACCESS_LOST, мультимонитор | Med | пересоздание дупликации; тесты на разных разрешениях |
| HW-кодеки (NVENC/QSV/AMF) недоступны | Med | SW-фолбэк H.264; автодетект |
| ETW/socket→PID неточен | Med | DNS-прокси как источник доменов; документировать ограничения |
| WHITELIST блокирует нужное | High | пустой allow-list не активирует; системные исключения (loopback, control, DNS-proxy) |
| LL-хуки не покрывают secure desktop | Med | документировать; OPAQUE overlay для учебного режима |
| АВ/EDR на SYSTEM+хуки | Med | подпись бинарников, white-listing; минимизировать инъекции |
| FFmpeg-лицензии | Med | OpenH264/AV1, консультация по лицензии |

## Open Questions
- Версии крэйтов (quinn/rustls/windows/ffmpeg-next) на момент старта.
- H.264/AV1 лицензионный выбор для бесплатного распространения.
- Нужен ли `run_as_user` в V1 (по умолчанию — SYSTEM-токен).
- Подтвердить объём V1 (MVP+P1 vs MVP только).
- Оболочки/таймауты/отмена для `terminal.exec`.
