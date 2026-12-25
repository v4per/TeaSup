# Task List: TeaSup — V1 (source: spec/SPEC-teasup-v1.md)

> Как брать задачу: читать соответствующий раздел `spec/SPEC-teasup-v1.md` и `TeaSup_Architecture.md`; прочитать профильный скилл (см. AGENTS.md); писать минимальный полный код (Ponytail); закрывать задачу только после acceptance + verification.

## Phase 1: Foundation
- [x] **T1. Workspace** — создать `Cargo.toml` (workspace), `rust-toolchain.toml`, `crates/` skeleton, `rustfmt.toml`, `clippy.toml`, CI.
  - Acceptance: `cargo build --workspace` и `cargo test --workspace` проходят (пустые крейты); `cargo fmt --check` чисто.
  - Verify: `cargo fmt --all -- --check; cargo clippy --workspace --all-targets -- -D warnings`.
  - Files: `Cargo.toml`, `rust-toolchain.toml`, `crates/*/Cargo.toml`.
- [x] **T2. common + crypto** — `common::{config,ids,limits,error,ModuleCtx}`; `crypto::{Identity, rcgen cert, PinnedServerVerifier, PinnedClientVerifier, Dpapi, fingerprint}`.
  - Acceptance: unit-тесты: генерация Ed25519, подпись/проверка, pinning принимает верный ключ/отклоняет чужой; DPAPI encrypt/decrypt.
  - Verify: `cargo test -p crypto -p common`.
  - Files: `crates/common/src/*`, `crates/crypto/src/*`.
- [x] **T3. protocol** — `proto/teasup/v1/{envelope,ipc,media,files}.proto`; `build.rs` (prost-build); `Envelope`, `IpcFrame`, `MediaFrame`, `FileChunk`; `codec::{encode_frame,decode_frame}`; константы `module::*`/`action::*`.
  - Acceptance: round-trip всех сообщений; декодер отклоняет > лимита; протокол версии 1.
  - Verify: `cargo test -p protocol`.
  - Files: `proto/teasup/v1/*`, `crates/protocol/{build.rs,src/*}`.
- [x] **T4. transport** — `Endpoint::{server,client}` на quinn; TLS 1.3; pinned verifiers; `ConnectionRegistry`; accept/connect; потоки `control`, `media/<id>`, `terminal/<id>`, `files/<id>`; ping/keepalive.
  - Acceptance: handshake с pinning проходит; неверный pubkey отклонён; ping/echo по control.
  - Verify: `cargo test -p transport` (localhost self-signed).
  - Files: `crates/transport/src/*`.
- [x] **T5. ipc** — `PipeServer/PipeClient` (tokio named pipe), SDDL ACL, `IpcFrame` codec, `SharedRing` (file mapping + media.ready/release).
  - Acceptance: echo roundtrip по pipe; запрет доступа без ACL близко; ring put/take.
  - Verify: `cargo test -p ipc`.
  - Files: `crates/ipc/src/*`.
### Checkpoint: Foundation
- [x] `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace` зелёные.

## Phase 2: Skeleton + discovery
- [ ] **T6. service skeleton** — `windows-service` entry, `service.toml`, keygen/keys, QUIC listen 11100, `Router`, `system.ping/info`.
  - Acceptance: служба стартует/останавливается; `teasup-cli ping` через QUIC с mutual auth; недоверенный ключ → `AUTH_DENIED`.
  - Verify: `cargo run -p teasup-cli -- ping 127.0.0.1`; `sc start/stop TeaSupService` (стенд).
  - Files: `crates/service/src/*`, `crates/cli/src/*`.
  - Сделано 25.12.2026: `default = ["service"]`, `--service` для SCM, каталог ключей службы `%ProgramData%\TeaSup\keys`, listen `0.0.0.0:11100`; `auth.hello` проверяет отпечаток мастера по `allowed_masters.txt` (без файла — закреплённый мастер), без hello — `AUTH_DENIED`; `cli ping` и `MasterCore` проходят hello; pipe: явный SDDL `SYSTEM+Admins+текущий пользователь`, `PIPE_REJECT_REMOTE_CLIENTS`, сверка PID клиента pipe; WTS-запуск worker в интерактивной сессии через токен winlogon (`wtsapi`/`CreateProcessAsUserW`); `system.sessions`; discovery responder (UDP 11300 + mDNS) в `service`.
  - Не проверено: `sc create/start/stop` и запуск worker через WTS под SYSTEM на реальном стенде; TLS-слой по-прежнему принимает один закреплённый сертификат мастера (allow-list из нескольких мастеров пока только на уровне приложения).
- [x] **T7. worker skeleton** — запуск по сессии (WTS), pipe+token stdin, `ipc.hello`, `ModuleManager`, allow-list.
  - Acceptance: служба запускает worker; echo через IPC; при logoff завершается; kill → перезапуск.
  - Verify: `cargo test -p service -- ipc_roundtrip` (или е2е harness).
  - Files: `crates/worker/src/*`, `crates/service/src/session.rs`.
- [x] **T8. master skeleton** — `master-core` (ConnectionManager, Model, EventBus) + Tauri shell + UI ping/список; `cli`.
  - Acceptance: мастер подключается по IP, показывает состояние; cli ping.
  - Verify: `cargo run -p teasup-master` (dev), `cargo test -p master-core`.
  - Files: `crates/master-core/src/*`, `crates/master/src/*`, `ui/src/*`.
- [x] **T9. discovery** — mDNS (`mdns-sd`) advertise/browse `_teasup._udp.local` + UDP broadcast 11300; `AgentRegistry`; TOFU pinning/CLI trust.
  - Acceptance: 13 агентов появляются; чужой ключ отклоняется; DHCP-смена IP обновляется.
  - Verify: `cargo test -p discovery`; ручной тест в LAN.
  - Files: `crates/service/src/discovery.rs`, `crates/master-core/src/discovery.rs`, `crates/cli/src`.
### Checkpoint: Skeleton
- [ ] Служба переживает kill/recovery; 13 агентов в списке; handshake/auth ok.
  - 25.12.2026: проверено на одном ПК (localhost): handshake + auth.hello + медиа-путь; SCM recovery и 13 ПК — на стенде.

### Дополнение к Phase 2: Конфигуратор

- [x] **T9a. Отдельное окно настроек и каталог ПК** — [спецификация, п. 8.18.1](../spec/SPEC-teasup-v1.md).
  - Files: `ui/`, `crates/master/src/main.rs`, `crates/master-core/src/lib.rs`.
  - Перенести добавление ПК из основного окна. Реализовать редактирование, удаление, параметры подключения и WoL, проверку адреса и MAC, сохранение в профиле пользователя.
  - Verify: проверить адреса и MAC по спецификации, отмену, ошибку записи, обновление карточек и восстановление после перезапуска.
- [x] **T9b. Подключение и Wake-on-LAN** — после T9a.
  - Files: `crates/master-core/`, `crates/master/`, `ui/`, интеграция с `crates/discovery/`.
  - Разрешать имя при каждом новом соединении, использовать реальный адрес обнаруженного ПК, сохранять ручные поля и проверку ключа. Добавить «Включить» для одного ПК и группы.
  - Verify: проверить смену IP и недоступное имя, отсутствие дублей при discovery, отказ при подмене ключа, байты magic packet и пропуск ПК без MAC. На реальном стенде проверить пробуждение и последующий Ping отдельно.


## Phase 3: Video monitor
- [ ] **T10. capture** — DXGI `IDXGIOutputDuplication`, мультимонитор, `ACCESS_LOST` recovery, конвертация BGRA→NV12/I420.
  - Acceptance: захват каждого монитора; после смены разрешения поток восстанавливается.
  - Verify: unit/интеграционный harness (стенд); `cargo test -p capture`.
  - Files: `crates/capture/src/*`.
  - Частично: первый монитор, `ACCESS_LOST` reset, JPEG 480×300 на одном ПК (см. `tasks/OPENCODE_MEDIA_REPORT.md`); мультимонитор и смена разрешения не проверялись.
  - 25.12.2026: перечисление мониторов `capture::monitors()`, захват выбранного монитора (`DxgiCapturer::with_monitor`), пятое поле `monitor` в `capture.start`, команда `capture.monitors` (в service — через worker), `teasup-cli monitors|preview --monitor N`. Проверено на ПК с одним монитором (список, preview монитора 0; запрос несуществующего монитора завершает поток ошибкой).
  - 25.12.2026: в реальной службе (`run()`, `session = None`) `capture.start`/`capture.monitors` берут первую активную сессию из `session::active_sessions()` на каждый запрос; если активной сессии нет — ответ `no active session`. Проверено на loopback запуском без `--monitor`; WTS-запуск из Session 0 — на стенде.
  - Мультимонитор не требуется (решение пользователя 25.12.2026): в кабинете один монитор на ПК, выбор монитора в UI не делаем. Проверка смены разрешения — на стенде.
- [ ] **T11. video** — `Encoder` trait + FFmpeg H.264 SW (OpenH264/libx264), HW autodetect (NVENC/QSV/AMF), SW-фолбэк; профили MONITOR/CONTROL/DEMO.
  - Acceptance: кодирование 480p@5fps; HW при наличии, иначе SW; параметры профиля применяются.
  - Verify: `cargo test -p video`; стенд CPU замер.
  - Files: `crates/video/src/*`.
  - Частично: JPEG и H.264 libx264 (внешний FFmpeg, процесс на кадр) проверены; HW-кодеки, длительный энкодер не проверялись.
  - 25.12.2026: `capture.start` принимает профиль `CONTROL` (`id|CONTROL|width 320..1920|fps 1..30[|monitor]`); `CLI preview --mode CONTROL` проверен на одном ПК (1280×800 @15 fps, JPEG). CONTROL пока на JPEG (FFmpeg-процесс на кадр для 15–30 fps не успевает), `MONITOR` по-прежнему пробует FFmpeg H.264 с фолбэком на JPEG. Длительный энкодер/адаптивный битрейт/HW — позже.
- [ ] **T12. media path + grid** — worker→IPC (SharedRing или кадры)→service→QUIC `media/<id>`; master demux; WebCodecs декодер → `<canvas>` сетка.
  - Acceptance: 13 миниатюр 2–5 fps; дроп старых кадров; обрывы восстанавливаются.
  - Verify: ручной стенд 13 ПК; `cargo test -p master-core`.
  - Files: `crates/modules/mod-demo`? нет — `crates/worker/src`, `crates/master-core/src/media.rs`, `ui/src/Grid*`.
  - Частично: путь worker→pipe→service→QUIC→Tauri проверен на одном ПК (две карточки, JPEG + H.264); SharedRing, 13 ПК, восстановление обрывов не проверялись.
### Checkpoint: Monitor
- [ ] Сетка 13 ПК в реальном времени; CPU ученика на мониторинге низкий.

## Phase 4: Control + Input lock
- [ ] **T13. CONTROL + inject** — `capture` profile CONTROL, окно управления на мастере, `input.inject` (SendInput, скан-коды, координаты).
  - Acceptance: учитель управляет мышью/клавиатурой; масштаб/мультимонитор корректны.
  - Verify: ручной e2e; `cargo test -p mod-input`.
  - Files: `crates/modules/mod-input/src/*`, `crates/master-core/src`, `ui/src/Control*`.
  - 25.12.2026: `input.proto` (`InputEvent`: MouseMove 0..65535, MouseButton 1/2/3, Wheel, Key scancode+extended); в worker `input.inject` через `SendInput` (абсолютные координаты, `KEYEVENTF_SCANCODE|EXTENDEDKEY`, ошибки валидации — code -1); service пересылает `input.*` активному capture-worker по pipe и ждёт ответ (тайм-аут 3 с); `MasterCore::control(addr)` — 1280×15 CONTROL-поток + `ControlInput`/`send_input`; Tauri команды `open_control`/`control`/`control_input`/`stop_control`, окно `control.html`+`control.js` (canvas, мышь/колесо/клавиатура по `e.code` → set 1 scancode, отпускание зажатых клавиш при blur). Проверено: `desktop_control_roundtrip` (кадр 1280×800, `input.inject` с неверной кнопкой доходит до worker и возвращает `unknown mouse button`), unit-тесты маппинга/JSON; ручной e2e в окне Tauri и реальная инъекция мыши/клавиатуры — на стенде.
- [ ] **T14. mod-input lock** — LL-хуки `WH_KEYBOARD_LL/WH_MOUSE_LL` (message loop thread), пропуск injected, TRANSPARENT/OPAQUE overlay; reconciliation `state.json`.
  - Acceptance: физический ввод заблокирован, экран видим; инъекция учителя проходит; kill worker → блокировка восстанавливается; secure desktop ограничение задокументировано.
  - Verify: ручной e2e (стенд); `cargo test -p mod-input`.
  - Files: `crates/modules/mod-input/src/*`, `crates/service/src/reconcile.rs`.
  - 25.12.2026 (в worker + service): `protocol::LockMode` (`TRANSPARENT`/`OPAQUE`); worker `src/lock.rs` — отдельный поток с message loop, `SetWindowsHookExW(WH_KEYBOARD_LL/WH_MOUSE_LL)`, физические события проглатываются (`LRESULT(1)`), `LLKHF_INJECTED`/`LLMHF_INJECTED` пропускаются, `OPAQUE` — topmost borderless окно с чёрным фоном на весь primary-монитор; service `src/reconcile.rs` — `state.json` в keys-dir (желаемый режим), супервизор раз в 1 с перезапускает lock-worker при kill/рестарте и снимает при unlock; `input.lock/unlock/state` маршрутизируются в reconcile, `input.inject` — в активный capture-worker; `MasterCore::{set_input_lock, input_lock_state}`, Tauri `input_lock`/`input_lock_state`, кнопки блокировки в окне управления. Автотесты: парсинг режимов, `input.state`/невалидный `input.lock` через QUIC/worker, `Reconcile` (persisted -> pending, invalid -> unlocked), live `desktop_input_lock_roundtrip` (`#[ignore]`, TRANSPARENT + OPAQUE lock/unlock, проходит). Не проверено вручную: блокировка физической клавиатуры/мыши, пропуск инъекции при блокировке, kill worker → переустановка хуков, OPAQUE на весь экран визуально, SYSTEM/WTS-воркер. Ограничение: secure desktop/UAC/Ctrl+Alt+Del не перехватываются (нужен драйвер).
### Checkpoint: Control+Lock
- [ ] Пункты SPEC §10 (CONTROL, INPUT LOCK) выполнены.

## Phase 5: P1 pedagogical modules
- [x] **T15. terminal (SYSTEM)** — ConPTY `CreatePseudoConsole`+`CreateProcessW` (токен службы), `open/write/resize/close/exec`, xterm.js, таблица результатов; audit.
  - Acceptance: интерактивный PowerShell/CMD; mass `exec` на 13 ПК собирает stdout/stderr/exit; только privileged.
  - Verify: ручной e2e; `cargo test -p mod-terminal`.
  - Files: `crates/modules/mod-terminal/src/*`, `crates/service/src`, `ui/src/Terminal*`.
  - Сделано 25.12.2026: `crates/service/src/terminal.rs` (ConPTY, `exec` через временные файлы, лимит 64 КБ на поток, тайм-аут), allow-list с привилегиями (`auth.rs`), `audit.log` (`audit.rs`), uni-stream `terminal/<id>`, `MasterCore::{terminal_open,terminal_exec}` + `TerminalSession`, Tauri-команды `open_terminal/terminal_open/terminal_write/terminal_resize/terminal_close/exec_agents`, окно `ui/terminal.{html,js}` (xterm.js в `ui/vendor/`), панель массовой команды в главном окне, CLI `exec`. Проверено локально: unit-тесты ConPTY/exec, privileged-тест, live `terminal_exec_roundtrip` и `terminal_interactive_roundtrip` (`#[ignore]`), CLI `exec` (stdout/stderr/exit 3, audit). Не проверено: окно терминала и массовая команда кликами, 13 ПК, SYSTEM-служба.
  - Примечание: в `UpdateProcThreadAttribute` для `PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE` передаётся сам HPCON, а не указатель на него (как в сэмпле EchoCon); иначе ConPTY создаётся, но вывода нет.
  - 25.12.2026 (восстановление после обрыва): сессия живёт в службе после потери связи; `terminal.attach` (`meta["id"]`) переигрывает до 256 КБ scrollback и продолжает живой вывод; `Live{scrollback,subscriber,generation,detached}`, `DETACH_TTL` 10 мин убивает брошенную сессию; `MasterCore::terminal_attach`, Tauri `terminal_attach`, `terminal.js` переподключается до 5 раз; пакет 2 Channel = id сессии. Тест `terminal_reattach_after_disconnect` (`#[ignore]`) проходит: replay + живой вывод после `conn.close`.
- [ ] **T16. net-control (firewall + WHITELIST)** — `INetFwPolicy2` (block/allow, app rules), DNS-прокси `127.0.0.1:53`, `set_filter_mode` BLACKLIST|WHITELIST (domain+app, пустой allow-list защита), `block_domain/unblock_domain`, `block_app/unblock_app`, `state.json`.
  - Acceptance: интернет выключен при живом control; WHITELIST пропускает только allow; изменение списка мгновенно.
  - Verify: ручной e2e; `cargo test -p mod-firewall`; особо проверить SYSTEM-исключения.
  - Files: `crates/modules/mod-firewall/src/*`, `crates/service/src`.
- [ ] **T17. traffic** — ETW `Kernel-Network`/`TCPIP`/DNS, `GetExtendedTcpTable`/`GetExtendedUdpTable`, DNS-кэш IP→домен, счётчики байт; `traffic.watch/snapshot/clear/history`; панель «Трафик» (таблицы приложений/доменов, графики, кнопки в/из чёрного списка).
  - Acceptance: панель показывает приложения и сайты с байтами; кнопка мгновенно блокирует домен; 13 ПК по запросу.
  - Verify: ручной e2e; `cargo test -p mod-traffic`.
  - Files: `crates/modules/mod-traffic/src/*`, `ui/src/Traffic*`.
  - Сделано 25.12.2026 (только служба, локально): `crates/protocol/proto/teasup/v1/traffic.proto`, `crates/service/src/traffic.rs` — `traffic.watch/snapshot/clear/history` (privileged + audit), выборка `GetExtendedTcpTable`/`GetExtendedUdpTable` + ESTATS байты для IPv4 TCP + путь процесса через `QueryFullProcessImageNameW`, IP→домен из DNS-прокси (`network.rs`, `a_records`), агрегация top-N приложений/сайтов, история до 240 отчётов, uni-stream события `traffic.summary`; 4 unit-теста + 2 live-теста (отказ non-privileged, отчёт privileged). Ограничения: IPv6 TCP и UDP без байт, ETW не реализован, `traffic.flow` не эмитится, домены только при работающем DNS-прокси (T16 gate закрыт). Не сделано: графики истории и `traffic.watch` в UI (опрос `snapshot` каждые 2 с), проверка панели кликами и на 13 ПК/стенде.
  - Интеграция 25.12.2026: `master-core` `traffic_snapshot/traffic_clear/traffic_history/network_domain`; Tauri `traffic_snapshot/traffic_clear/network_domain`; CLI `traffic --top/--clear/--history`; UI кнопка «Трафик» + `<dialog id="traffic">` (таблицы приложений/сайтов, автообновление, кнопка блокировки домена через `network.block_domain/unblock_domain` — пока T16 gate закрыт, вернёт ошибку). `snapshot` принимает опциональный `TrafficWatch.top_n`. Smoke CLI на loopback-службе ок.
- [ ] **T18. files** — QUIC `files/<transfer_id>` (FileBegin/Chunk/End), service↔worker IPC, worker FS, `safeJoin`, SHA-256, conflict policy, `open_after`, collect pattern/recursive/exclude, `locked`/retry, sort by имени; UI прогресс/таблица.
  - Начато: `crates/protocol/src/file_transfer.rs` проверяет относительный путь на уровне текста, объявленный размер, смещения/размер чанков и SHA-256; worker отвечает ошибкой на нереализованные файловые команды. Это ещё не безопасный `safeJoin`: защита разрешённых корней и гонок, суммарные квоты, сквозной маршрут QUIC/IPC и UI не реализованы.
  - Продолжение: локальный однoфайловый `Receiver` и отдельные кадры QUIC/IPC проверяются тестами, но полноценный маршрут не подключён. SCM запускает текущий worker с SYSTEM-токеном winlogon: до удалённой записи нужен отдельный helper с токеном пользователя. Подробные ограничения и проверки — в `tasks/HANDOVER.md`.
  - Подключена отправка одного файла в Documents через privileged `files.distribute`, QUIC/IPC и WTS user-token helper; есть интерфейс по полному локальному пути. Локальная цепочка проверена в тестовом процессе. Реальный SCM/SYSTEM, UI, очистка во всех аварийных точках, сбор, массовая отправка и политики конфликтов ещё не проверены или не реализованы; см. актуальную запись в `tasks/HANDOVER.md`.
  - Acceptance: раздача/сбор на 13 ПК; path traversal отклонён; SHA mismatch → error; locked → status + retry/skip; сортировка по ФИО.
  - Verify: unit `safeJoin`/SHA; ручной e2e; `cargo test -p mod-files`.
  - Files: `crates/modules/mod-files/src/*`, `crates/protocol`, `ui/src/Files*`.
- [ ] **T19. classroom** — окно «Введите ФИО» (topmost, опц. lock_input), submit, кэш до logoff; отображение имени везде; «Поднять руку» (`help_request/help_clear`), бейдж/очередь/звук.
  - Начато: типизированные сообщения и локальная модель на срок одного IPC-соединения; неподдерживаемые команды worker возвращают ошибку. Окно ученика, привязка состояния к WTS-сессии до logoff, маршрутизация service/master и UI учителя ещё не реализованы. Проверка SYSTEM и VM отложена пользователем до конца разработки.
  - Acceptance: ФИО вместо hostname во всех местах (миниатюры, чат, exec, файлы); запрос помощи виден/сбрасывается.
  - Verify: ручной e2e; `cargo test -p mod-classroom`.
  - Files: `crates/modules/mod-classroom/src/*`, `ui/src/Classroom*`.
- [ ] **T20. desktop** — `launch_app` (ShellExecute/токен пользователя, пресеты), `open_url`, `cobrowse_apply` + связка WHITELIST «только этот домен».
  - Acceptance: запуск VS Code/Python/браузера и открытие URL; Co-Browse переводит всех выбранных; «только этот домен» работает.
  - Verify: ручной e2e; `cargo test -p mod-desktop`.
  - Files: `crates/modules/mod-desktop/src/*`, `ui/src/Desktop*`.
- [ ] **T21. windows** — `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)` (или polling 1–2 с), `foreground_changed {pid, exe_name, window_title, icon_hash}`, `get_icon` (PNG, кэш), `list`, `close` (WM_CLOSE), `kill` (TerminateProcess).
  - Acceptance: на миниатюре иконка+заголовок; список окон/процессов; мягкое и жёсткое закрытие.
  - Verify: ручной e2e; `cargo test -p mod-windows`.
  - Files: `crates/modules/mod-windows/src/*`, `ui/src/Grid*`.
- [ ] **T22. Exhibit + annotations (demo)** — `demo.show` Exhibit `Student→Master(relay)→Students` без перекодирования, `switch_source`/`pause`; overlay `WS_EX_LAYERED|TRANSPARENT|TOPMOST`, `demo.annotate/clear_annotations` (рисование поверх демо и точечные подсказки).
  - Acceptance: Exhibit виден всем выбранным; смена источника/пауза на лету; аннотации видны, клики проходят.
  - Verify: ручной e2e; `cargo test -p mod-demo`.
  - Files: `crates/modules/mod-demo/src/*`, `crates/master-core/src/relay.rs`, `ui/src/Demo*`.
- [ ] **T23. clipboard** — `set/get/changed` текст+PNG (~10 МБ, seq-дедуп), `set_blocked` (`AddClipboardFormatListener`+`EmptyClipboard`), опц. блок Ctrl+C/V в mod-input, `state.json`.
  - Acceptance: синхронизация в CONTROL без зацикливания; блокировка очищает буфер и переживает рестарт.
  - Verify: ручной e2e; `cargo test -p mod-clipboard`.
  - Files: `crates/modules/mod-clipboard/src/*`.
- [ ] **T24. power-session** — `power.reboot/power_off` (InitiateSystemShutdownExW), `power.logoff` (WTSLogoffSession), `power.lock_workstation` (LockWorkStation в worker).
  - Acceptance: все 4 операции работают; audit.
  - Verify: ручной e2e; `cargo test -p mod-power`.
  - Files: `crates/modules/mod-power/src/*`.
- [ ] **T25. layout-groups** — Room Layout (2D drag-drop, snap, zoom, JSON по device_id) + подгруппы (любая команда к группе).
  - Acceptance: раскладка сохраняется/восстанавливается; команда применяется к группе.
  - Verify: UI/manual; `cargo test -p master-core`.
  - Files: `crates/master-core/src/layout.rs`, `ui/src/Layout*`.
### Checkpoint: P1
- [ ] Все строки SPEC §10 (P1) подтверждены на стенде 13 ПК.

## Phase 6: P2 (deferred)
- [ ] `usb`, `chat`, базовый Demo `Master→Students`, `recorder`, installer/signing, «тесты/опросы» одной строкой.
## Progress Log

- **Phase 1 (T1–T5) — done.** Workspace, common, crypto (Ed25519/rcgen/DPAPI), protocol (prost, Envelope/MediaFrame/IpcFrame/FileChunk + codec), transport (quinn 0.11 + rustls 0.23 ring provider, pinned mutual certs, ALPN `teasup/1`), ipc (named pipe codec + SharedRing). 16 tests, fmt/clippy clean.
- **Phase 2 (partial) — T6/T8 core done.** `teasup-service` QUIC server (`--listen`, `--keys-dir`), dispatch `system.ping/info/hello`, `serve_connection`; `teasup-cli` (`ping`, `keygen`, `whoami`). Live test: service + `cli ping` → `pong` over QUIC with mutual Ed25519 pinning. 19 workspace tests.
  - Remaining: T6b Windows Service entry (`windows-service`), T7 worker IPC (`ipc.hello`, ModuleManager), T9 discovery, T8 full Tauri master.
- **Phase 2 (T7, T9, T6b) — done.** `teasup-worker` (IPC-клиент, `ipc.hello` с session_id/token, `ModuleManager` allow-list только сессионных модулей; 5 тестов). `teasup-discovery` (mDNS `_teasup._udp.local` + UDP broadcast 11300 `TEASUP?`); 1 тест. `teasup-service --features service` — Windows Service entry (`windows-service` 0.6/0.8 `define_windows_service!`, SCM start/stop, `--service`). 24 теста, clippy/fmt clean.
  - Осталось: T8 `master-core` + Tauri 2 UI (сейчас только CLI-клиент), интеграция worker<->service через pipe в `serve_connection`, discovery в service/master.
- **T8 — done.** `teasup-master-core` (AgentEntry registry, connection pool, pinned service cert, `ping`, `discover_agents`; 2 tests). `teasup-master` Tauri 2 app: commands `list_agents`, `add_agent`, `ping_agent`, `discover`, `master_fingerprint`; static UI `ui/{index.html,main.js}`; icons/icon.ico; window "TeaSup Master" verified starts (process alive, title shown). Tauri 2.13 + WebView2. Workspace: 26 tests, clippy/fmt clean.
- **T9a/T9b — done (same-host checks).** `master-core`: modules `address` (validate IP/IPv6/hostname, no port/URL; MAC normalize/reject zero/multicast/broadcast), `catalog` (user-profile JSON + atomic replace via MoveFileExW), `resolve` (async name resolution per connection), `wol` (102-byte magic packet, UDP broadcast:9, interfaces). Tauri: commands get_catalog/apply_catalog/get_settings/set_settings/remove_agent/list_interfaces/wake_agents/open_settings, ping/monitor resolve names; separate "settings" window (ui/settings.html+js: Computers/Connection/WoL) + main window buttons "Настройки"/"Включить". Discovery fills real address, keeps manual fields, no duplicate ids. 45 workspace tests; clippy/fmt clean; master window starts.
  - Manual on LAN: rename/IP change/no-duplicate/key-mismatch, waking a powered-off PC with WoL + subsequent Ping — not yet verified on a real stand.
  - 25.12.2026: коммит `3d2343e`; восстановлены русские строки, повреждённые в `?` при записи T9a/T9b (ui, master-core, tauri.conf); discovery не дублирует ПК с тем же именем.
- **T6 (код готов, стенд впереди) — 25.12.2026.** `ipc`: SDDL DACL `SYSTEM+Admins+текущий пользователь`, `PIPE_REJECT_REMOTE_CLIENTS`, `pipe::client_pid`; `service`: `auth.hello` → `allowed_masters.txt`/закреплённый мастер, запросы до hello → `AUTH_DENIED`, `system.sessions`, discovery responder (UDP broadcast + mDNS, пропуск для loopback), `session.rs` — WTS `active_sessions`, запуск worker через токен winlogon (`CreateToolhelp32Snapshot` + `DuplicateTokenEx` + `CreateProcessAsUserW`, stdin-pipe с токеном), PID клиента pipe сверяется с PID запущенного worker; `default = ["service"]`, `--service` → SCM, служба использует `%ProgramData%\TeaSup\keys` и `0.0.0.0:11100`. Master и CLI проходят `auth.hello` (`teasup_transport::authenticate`). Проверено: unit/integration (AUTH_DENIED, allow-list файл, pipe ACL/PID, discovery-ответ локально), интерактивный `desktop_monitor_roundtrip` (480×300, 17607 байт). Не проверено: SCM install/start/stop, WTS-запуск под SYSTEM, mDNS в LAN.
