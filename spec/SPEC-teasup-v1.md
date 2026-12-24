# Spec: TeaSup — V1 (Next-Gen Veyon)

> Статус: **draft, ожидает утверждения**. Источник: `TeaSup_Architecture.md`, `DEVELOPMENT_PLAN.md`, `Veyon_Audit.md`, `spec/capability-map.md`.
> Реализуется на Windows 10/11 x64, 13 ПК (12 ученических + учительский). Только user-space, без драйверов ядра. Весь трафик — QUIC + TLS 1.3.

---

## 1. Objective

Построить систему управления компьютерным классом, которая:
- позволяет учителю видеть экраны всех ПК (сетка) и управлять ими в реальном времени;
- даёт быстрый контроль (блокировка ввода, терминал SYSTEM, USB, сеть/сайты/трафик, питание, окна/процессы, буфер обмена, чат, файлы, демо, Exhibit, аннотации, регистрация учеников, «Поднять руку», запуск приложений/URL, рассадка/подгруппы);
- работает по защищённому каналу (QUIC/TLS 1.3, Ed25519 pinning) и без драйверов ядра;
- разворачивается на 13 ПК с минимальной ручной настройкой (discovery).

**Успех V1:** учитель видит 13 миниатюр в реальном времени, может управлять ПК (просмотр/ввод), блокировать ввод, открыть SYSTEM-терминал, включить белый список сайтов/приложений, раздать/собрать файлы, запустить Exhibit ученика, видеть активное окно и трафик, и всё это поверх шифрованного QUIC-канала без драйверов ядра.

> Примечание: V1 = MVP + P1-модули из `TeaSup_Architecture.md` §10. P2 (USB, чат, базовый демо, запись, упаковка) — в следующих версиях.

---

## 2. Tech Stack (версии проверить на старте)

| Слой | Технология | Версия/крэйт |
|---|---|---|
| Язык | Rust stable, edition 2021 | `x86_64-pc-windows-msvc` |
| Асинхронность | `tokio` (full), `async-trait`, `futures` | tokio 1.x |
| QUIC/TLS | `quinn` + `rustls` (TLS 1.3), `rcgen` (self-signed Ed25519), `ed25519-dalek`, `x25519-dalek`, `ring`/`sha2` | quinn 0.11+, rustls 0.23+ |
| WinAPI | `windows` crate (features: Win32_System_*, Win32_NetworkManagement_IpHelper, Win32_Security, Win32_System_Services, Win32_System_Threading, Win32_System_ProcessStatus, Win32_System_Console, Win32_System_SystemInformation, Win32_System_Registry, Win32_NetworkManagement_NetManagement, Win32_NetworkManagement_Teredo?/Firewall, Win32_System_WindowsProgramming, Win32_System_Com, Win32_System_Variant, Win32_UI_WindowsAndMessaging, Win32_System_Diagnostics_Etw, Win32_System_RestartManager, Win32_Graphics_Dxgi? см. ниже) | актуальный |
| Служба Windows | `windows-service` | 0.7+ |
| Упаковка proto | `prost`, `prost-types`, `prost-build` (build.rs) | 0.13+ |
| FFmpeg | `ffmpeg-next` (bundled/системный) | 7.x; HW: NVENC/QSV/AMF |
| DXGI | через `windows` crate (Win32_Graphics_Dxgi, Direct3D11, Dxgi) | — |
| Терминал-UI | Tauri 2 + React/TS/Vite + xterm.js + WebCodecs | Tauri 2.x |
| Discovery | `mdns-sd` + UDP broadcast | 0.11+ |
| Сериализация | `serde`, `serde_json`, `toml` | — |
| Ошибки/логи | `thiserror`, `anyhow`, `tracing`, `tracing-subscriber` | — |
| Крипто-хранилище | DPAPI (Win32_Cryptography_DataProtection) для ключей | — |

**Ключевые решения:**
- **QUIC + TLS 1.3** (не TCP) — один UDP-порт 11100, мультиплексирование `control`/`media/<id>`/`terminal/<id>`/`files/<transfer_id>`, 0-RTT, QUIC datagrams опционально.
- **Взаимная аутентификация** — self-signed X.509 (Ed25519), кастомные rustls-верификаторы с pinning по публичному ключу; после рукопожатия `auth.hello`.
- **Без RFB/VNC и без Interception/драйверов.**
- **Один `teasup-service` (Session 0, SYSTEM)** — сеть, ключи, host-модули; **`teasup-worker` (Session N)** — сессионные модули; IPC = named pipe + shared memory.

---

## 3. Commands (PowerShell, Windows)

```powershell
# Форматирование и линт
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# Сборка
cargo build --workspace
cargo build -p teasup-service --release

# Тесты
cargo test --workspace
cargo test -p protocol -- --nocapture

# Запуск службы/воркера/мастера (dev)
cargo run -p teasup-service -- --config .\dev\service.toml
cargo run -p teasup-worker -- --session-id 1 --pipe \\.\pipe\teasup-dev
cargo run -p teasup-master          # Tauri dev
cargo run -p teasup-cli -- ping 127.0.0.1
cargo run -p teasup-cli -- keygen agent --out keys/agent

# Установка службы (админ)
sc.exe create TeaSupService binPath= "<path>\teasup-service.exe" start= auto
sc.exe start TeaSupService

# Будущие проверки e2e (после каркаса)
cargo test -p e2e --test handshake
cargo test -p e2e --test monitor_flow
```

---

## 4. Project Structure (реализуем)

```
E:\TeaSup\
├─ Cargo.toml                      # workspace: members = ["crates/*", "crates/modules/*"]
├─ rust-toolchain.toml             # channel = "stable", target x86_64-pc-windows-msvc
├─ rustfmt.toml / clippy.toml
├─ proto/teasup/v1/*.proto         # envelope.proto, media.proto, ipc.proto, modules/*.proto
├─ crates/
│  ├─ common/                      # config, tracing, error, ids, constants, limits
│  ├─ crypto/                      # Ed25519 identity, rcgen cert, pinned rustls verifier, DPAPI
│  ├─ protocol/                    # prost (build.rs), constants module/action, codec framing
│  ├─ transport/                   # quinn endpoint, tls, connection registry, stream demux
│  ├─ ipc/                         # named pipe (tokio windows named_pipe), shared-memory ring, ACL
│  ├─ capture/                     # DXGI Desktop Duplication, monitors, frame conversion
│  ├─ video/                       # Encoder/Decoder traits, ffmpeg hw+sw, bitrate control
│  ├─ service/                     # teasup-service binary (Session 0, SYSTEM)
│  ├─ worker/                      # teasup-worker binary (Session N)
│  ├─ master-core/                 # connection pool, model, demux, recorder, groups, layout
│  ├─ master/                      # Tauri 2 src-tauri binary + commands/events
│  └─ cli/                         # teasup-cli
│  └─ modules/
│     ├─ mod-usb/                  ├─ mod-firewall/     ├─ mod-traffic/
│     ├─ mod-terminal/             ├─ mod-power/        ├─ mod-input/
│     ├─ mod-clipboard/            ├─ mod-chat/         ├─ mod-classroom/
│     ├─ mod-desktop/              ├─ mod-files/        ├─ mod-windows/
│     └─ mod-demo/
├─ ui/                             # React/TS + Vite (Tauri frontend)
├─ tests/                          # e2e, тестовые ВМ/стенд
├─ installer/                      # WiX/NSIS + манифест службы
└─ docs/                           # ADR, протокол, безопасность
```

**Правила размещения:** один крейт = одна ответственность; `modules/*` зависят только от `protocol`/`ipc` и trait `AgentModule`; `service`/`worker` собирают нужные модули; `master-core` не зависит от UI; UI общается с `master-core` через Tauri commands/events.

---

## 5. Code Style (эталон)

```rust
// crates/modules/mod-input/src/lib.rs
use teasup_protocol::{Envelope, Request, Response, module, action};
use teasup_common::{Error, Result, ModuleCtx};

pub struct InputModule;

#[async_trait::async_trait]
impl AgentModule for InputModule {
    fn name(&self) -> &'static str { module::INPUT }
    fn actions(&self) -> &'static [&'static str] { &[action::LOCK, action::UNLOCK, action::INJECT] }

    async fn handle(&self, ctx: ModuleCtx, req: Request) -> Result<Response> {
        let action = req.action(&ctx)?;                 // разбор Envelope
        match action {
            action::LOCK   => self.lock(&ctx, req.payload()).await,
            action::UNLOCK => self.unlock(&ctx).await,
            action::INJECT => self.inject(&ctx, req.payload()).await,
            _ => Err(Error::UnsupportedAction),
        }
    }
}
```

**Конвенции:** имена модулей/экшенов — `snake_case` константы; ошибки — `thiserror` enum; никаких `unwrap()` в сетевом/системном коде (кроме тестов и `const`); `unsafe` только в тонких WinAPI-обёртках с комментарием безопасности; лимиты — константы в `common::limit`.

---

## 6. Testing Strategy

- **Unit:** `crypto` (Ed25519 подпись/проверка, pinning), `protocol` (round-trip proto, лимиты фреймов), `ipc` (кодек, ACL), парсеры адресов/путей (`safeJoin`).
- **Integration (localhost):** service ↔ worker IPC, master ↔ service QUIC handshake, `files` chunk transfer, `windows` list, `classroom` submit.
- **E2E (стенд/ВМ):** мониторинг 13 ПК, CONTROL + ввод, блокировка, Exhibit, терминал, network WHITELIST, файлы.
- **Fuzzing:** `proto`-декодеры (`Envelope`, `IpcFrame`, `FileChunk`), wildcard/domain matching.
- **CI:** `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace`, сборка MSI/NSIS; матрица Windows 10/11.
- **Покрытие:** новые модули — минимум один тест на happy path + ошибки; критические (crypto, auth, path validation) — полные ветки.

---

## 7. Boundaries

- **Always:** валидировать путь (`safeJoin`), проверять SHA-256, лимиты размеров, auth/allow-list, писать audit для привилегированных модулей, `cargo fmt/clippy/test` перед коммитом.
- **Ask first:** изменение proto-контракта (breaking), добавление зависимостей, изменение ACL/прав службы, новые модули вне карты, `unsafe` в новых местах, изменение `service.toml`-схемы.
- **Never:** драйверы ядра; RFB/VNC; передача трафика без TLS; выполнение пользовательских команд из SYSTEM-терминала без `privileged`-проверки; логирование секретов/ключей; коммит приватных ключей; обход `safeJoin`.

---

## 8. Детальная спецификация модулей

> Формат: **процесс • ответственные • команды/события • Windows API • лимиты/безопасность • критерий готовности**.

### 8.1. `core` / `common` / `crypto` / `protocol` / `transport` / `ipc`
- **common:** `service.toml`/`worker.toml`/`master.toml` (serde/toml), `tracing` init, `DeviceId` (UUID), `SessionId(u32)`, `ModuleCtx`, константы `limit::{CONTROL_MAX=256KiB, MEDIA_MAX=4MiB, FILE_CHUNK=4MiB, CLIPBOARD_MAX=10MiB}`.
- **crypto:** `Identity { private: Ed25519, public: Ed25519 }`; генерация; `Certificate` через `rcgen`; `PinnedServerVerifier`/`PinnedClientVerifier` (rustls); fingerprint SHA-256; `Dpapi`-обёртка; `AuthHello/AuthOk` payload.
- **protocol:** `Envelope {protocol_version, request_id, module, action, body: Request|Response|Event, meta}`; `MediaFrame`; `IpcFrame`; `FileChunk`; константы `module::*`, `action::*`; `codec::{encode_frame, decode_frame}`.
- **transport:** `Endpoint::server(cfg)` / `Endpoint::client(cfg)` на `quinn`; TLS 1.3; `ConnectionRegistry`; accept/connect; открытие стримов `control`, `media/<id>`, `terminal/<id>`, `files/<id>`; ping/keepalive.
- **ipc:** `PipeServer`/`PipeClient` (tokio named pipe), SDDL ACL (SYSTEM+Admins, reject remote), `IpcFrame` кодек; `SharedRing` (file mapping `Local\teasup-media-<sid>-<stream>`) с уведомлениями `media.ready`/`media.release`.
- **Критерий:** `crypto`/`protocol` unit-тесты зелёные; QUIC handshake с pinning проходит; `ipc` echo roundtrip.

### 8.2. `service` (Session 0, SYSTEM)
- **Ответственность:** Windows-служба (`windows-service`), `LocalSystem`, recovery SCM; QUIC-сервер на UDP `11100`; auth/authz (`allowed_masters`, `privileged`-флаг); `Router` `(module, action) → local module | worker IPC`; `SessionManager` (WTS enumerate/events, запуск/надзор `worker`, одноразовый pipe + токен в stdin); `discovery` responder; `reconciler` (чтение `state.json` → применение `usb.blocked`, `network.*`, `clipboard.blocked`, `input.locked`); `audit.log`.
- **Команды:** `system.ping/info/sessions`, `terminal.*`, `usb.*`, `network.*`, `traffic.*`, `power.reboot/power_off/logoff`, `files.*` (net-часть), `clipboard.set_blocked` (routing), `windows.kill` (service-часть), `discovery` events.
- **Критерий:** служба устанавливается/стартует/переживает kill (SCM recovery); `teasup-cli ping` проходит mutual Ed25519; `auth.hello` с недоверенным ключом → `AUTH_DENIED`; worker перезапускается.

### 8.3. `worker` (Session N)
- **Ответственность:** запуск службой (`CreateProcessAsUser` с токеном winlogon по умолчанию; `run_as_user` — опция); чтение токена из stdin; `ipc.hello`; `ModuleManager` с allow-list (`capture`, `input`, `clipboard`, `chat`, `demo`, `classroom`, `desktop`, `files`, `windows`, `power.lock_workstation`); `MessageLoop`; восстановление блокировок.
- **Критерий:** IPC echo; при logoff завершается; при `kill` служба перезапускает и применяет `state.json`.

### 8.4. `capture-video`
- **Команды:** `capture.start {stream_id, mode: MONITOR|CONTROL|DEMO, max_width, max_fps, codec, auto}`, `stop`, `update`, `monitors`.
- **API:** `IDXGIOutputDuplication` (`AcquireNextFrame`, `ReleaseFrame`), обработка `DXGI_ERROR_ACCESS_LOST` (пересоздание), мультимонитор per output; конвертация BGRA→NV12/I420; FFmpeg-энкодер (H.264: OpenH264/libx264 SW + NVENC/QSV/AMF HW; VP8/VP9; AV1 позже); профили: `MONITOR` 2–5 fps/downscale/300–800 кбит/с; `CONTROL` 15–30 fps/адаптивный битрейт; `DEMO` как источник для Exhibit.
- **Транспорт:** worker → служба по IPC (media канал) → QUIC uni-stream `media/<id>`; дроп старых кадров (backpressure).
- **Критерий:** сетка 13 ПК; `CONTROL`-поток декодируется в UI; восстановление после смены разрешения.

### 8.5. `input-lock`
- **Команды:** `input.lock {mode: TRANSPARENT|OPAQUE}`, `unlock`, `inject {kind, key/code, x, y, button}`, `state`.
- **API:** отдельный поток с message loop; `SetWindowsHookEx(WH_KEYBOARD_LL/WH_MOUSE_LL)` — пропуск `LLKHF_INJECTED`/`LLMHF_INJECTED`, `return 1` для физического ввода; `SendInput` для инъекции; `OPAQUE` — topmost borderless-окно; `TRANSPARENT` — без окна, экран виден.
- **Ограничения:** secure desktop/UAC/Ctrl+Alt+Del не перехватываются без драйвера; при `run_as_user` elevated-окна не покрываются.
- **Критерий:** физический ввод заблокирован (включая Win/Alt+Tab в OPAQUE), ввод учителя проходит; kill worker → переустановка.

### 8.6. `terminal` (service, всегда SYSTEM)
- **Команды:** `terminal.open {shell, cols, rows}`, `terminal.write`, `terminal.resize`, `terminal.close`, `terminal.exec {shell, script, timeout}`.
- **API:** `CreatePseudoConsole` + `CreateProcessW` c `PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE` от токена службы (SYSTEM); санитизированное окружение; `ReadFile`/`WriteFile` pipes; `ResizePseudoConsole`; сбор `stdout/stderr/exit code` для `exec`.
- **Безопасность:** только `privileged`-мастера; audit (команда-хэш, exit code); опц. confirm/read-only.
- **Критерий:** интерактивный PowerShell/CMD; mass `exec` по 13 ПК с таблицей.

### 8.7. `usb` (service)
- **Команды:** `usb.set_blocked {blocked}`, `eject`, `status`.
- **API:** реестр `HKLM\SYSTEM\CurrentControlSet\Services\USBSTOR\Start` (4/3); watchdog `interval(3s)` с восстановлением и tamper-событием; SetupAPI `SetupDiGetClassDevs`/`CM_Request_Device_EjectW`/`DIF_REMOVE`; медиа: Core Audio `IAudioEndpointVolume::SetMute`, SetupAPI `DIF_PROPERTYCHANGE` disable.
- **Критерий:** ручное изменение значения возвращается за ≤3 с; eject работает; состояние переживает рестарт.

### 8.8. `net-control` (firewall + traffic, service)
- **Команды:** `network.block_internet {blocked, allow_master}`, `set_filter_mode {mode: BLACKLIST|WHITELIST}`, `set_domain_filter {mode, domains[]}`, `block_domain/unblock_domain`, `block_app/unblock_app`, `set_app_rules`, `status`; `traffic.watch {interval_ms, top_n}`, `snapshot`, `clear`, `history`; события `traffic.flow`, `traffic.summary`.
- **WHITELIST:** DNS-прокси резолвит только `domain_allowlist` (иначе NXDOMAIN); брандмауэр default-deny, allow только `app_allowlist` + loopback + UDP 11100 к LocalSubnet + системный DNS-прокси; пустой allow-list не активирует режим без подтверждения.
- **API:** `INetFwPolicy2` (COM) группы `TeaSup-*`, при необходимости WFP (`FwpmFilterAdd`); DNS-прокси на `127.0.0.1:53` (UDP/TCP) + блок исходящего 53/853; ETW `Microsoft-Windows-Kernel-Network`/`TCPIP`/DNS, `GetExtendedTcpTable`/`GetExtendedUdpTable` (iphlpapi), `GetPerTcpConnectionEStats`.
- **UI (master):** панель «Трафик»: таблицы приложений/сайтов, графики, кнопки «в/из чёрного списка», индикатор режима.
- **Ограничения:** DoH/DoT/прямые IP обходят DNS; socket→PID неточен для коротких соединений.
- **Критерий:** «интернет выключен, связь с мастером жива»; WHITELIST блокирует всё, кроме разрешённого; панель трафика показывает приложения и домены; изменение списка применяется мгновенно.

### 8.9. `power-session`
- **Команды:** `power.reboot {delay_sec}`, `power.power_off {delay_sec}`, `power.logoff {session_id?, force, delay_sec}`, `power.lock_workstation {}`.
- **API:** `InitiateSystemShutdownExW` (в службе, `SeShutdownPrivilege`), `WTSLogoffSession` (служба), `LockWorkStation` (worker).
- **Критерий:** reboot/power_off/logoff/lock работают; audit.

### 8.10. `files` (service + worker)
- **Команды:** `files.distribute {transfer_id, files[], dest_dir, conflict: OVERWRITE|RENAME|SKIP, open_after}`, `files.collect {transfer_id, pattern, recursive, exclude[], dest_folder}`, `cancel`, `retry`, `status`; события `files.progress`, `files.result`.
- **Транспорт:** QUIC bi-stream `files/<transfer_id>` — `FileBegin` → чанки `FileChunk {offset, data}` (≤4 МиБ) → `FileEnd {sha256}`; служба проксирует в worker по IPC; worker выполняет ФС-операции в сессии пользователя.
- **Безопасность:** `safeJoin` (запрет `..`, абсолютных/корневых путей), разрешённые корни (Desktop/Documents/lesson), лимит суммы, SHA-256 проверка, обработка занятых фалов (`FILE_SHARE_READ|FILE_SHARE_WRITE`, статус `locked` + retry/skip).
- **UI:** прогресс-бар, таблица по ПК; сортировка `<сбор>/<дата>/<ФИО|hostname>/`; ФИО из `classroom`.
- **Критерий:** раздача и сбор на 13 ПК; конфликт имён по политике; занятый файл → `locked`; подмена/повреждение → ошибка SHA-256.

### 8.11. `classroom` (worker + service)
- **Команды:** `classroom.register_prompt {lock_input?}`, `register_submit {name}`, `set_display_name`, `help_request {text?}`, `help_clear`.
- **API:** окно «Введите ФИО» (Win32 topmost, опц. с `mod-input` блокировкой); трей/кнопка «Позвать учителя»; master: бейдж/подсветка, очередь, звук, быстрые действия.
- **Хранение:** имя в сессии урока на мастере + кэш в службе до logoff; используется в UI, чате, `exec`, путях `files`.
- **Критерий:** имя отображается вместо hostname везде; запрос помощи виден и сбрасывается.

### 8.12. `desktop` (worker)
- **Команды:** `desktop.launch_app {path_or_preset, args}`, `open_url {url}`, `cobrowse_apply {urls[], allow_only_domain?}`, `presets`.
- **API:** `ShellExecuteW`/`CreateProcessAsUser` с токеном пользователя; `HKCU\...\UrlAssociations` для URL по умолчанию; Co-Browse связывается с `network.set_filter_mode` (WHITELIST + `domain_allowlist={domain}`).
- **Критерий:** запуск VS Code/Python/браузера и открытие URL; Co-Browse переводит всех выбранных на URL; «разрешить только этот домен» работает.

### 8.13. `windows` (worker + service)
- **Команды:** `windows.foreground` (событие `windows.foreground_changed {pid, exe_name, window_title, icon_hash}`), `list`, `close {hwnd}`, `kill {pid}`, `get_icon {exe_path}`.
- **API:** `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)` или polling 1–2 с; `EnumWindows`/`GetWindowThreadProcessId`/`GetWindowTextW`; `PostMessage(WM_CLOSE)`; `TerminateProcess`; извлечение иконки (`SHGetFileInfo`/`ExtractIconEx`) → PNG, кэш на мастере по `icon_hash`.
- **Критерий:** на миниатюре иконка+заголовок активного окна; список окон; мягкое/жёсткое закрытие.

### 8.14. `demo` (worker + master-core)
- **Команды:** `demo.show {stream_id, fullscreen}`, `hide`, `pause`, `resume`, `switch_source {student_uid}`, `annotate {strokes[], color, width, clear}`, `clear_annotations`.
- **Exhibit:** `Student→Master(relay)→Other Students`: мастер берёт `capture.start` (DEMO) у ученика и **ретранслирует закодированные кадры без перекодирования** остальным; прямых соединений ученик↔ученик нет; переключение источника/пауза на лету.
- **Аннотации:** overlay `WS_EX_LAYERED|WS_EX_TRANSPARENT|WS_EX_TOPMOST`; рисование в ЛКМ; рисование поверх демо и точечные подсказки ученику без перехвата его мыши.
- **Критерий:** Exhibit на 13 ПК без перекодирования; пауза/смена источника; аннотации видны, клики проходят.

### 8.15. `clipboard` (worker + service)
- **Команды:** `clipboard.set {mime: text|image/png, data, seq}`, `get`, `set_blocked {blocked}`, `sync_config {enabled}`; событие `clipboard.changed`.
- **API:** `OpenClipboard`/`GetClipboardData`/`SetClipboardData`/`EmptyClipboard`; `AddClipboardFormatListener` + `WM_CLIPBOARDUPDATE` (очистка при блокировке); опц. блок `Ctrl+C/V/Insert/Shift+Insert` в `mod-input`; дедуп по `seq`/версии; лимит ~10 МБ.
- **Критерий:** синхронизация текст/PNG в CONTROL, без зацикливания; блокировка очищает буфер и переживает рестарт.

### 8.16. `chat` (worker + service)
- **Команды:** `chat.send {target?, text}`, `broadcast {text}`; событие `chat.message {from, text, ts}`; нативное окно/тост в сессии ученика; история на мастере.
- **Критерий:** адресное и общее сообщение доходит и отображается; ответ ученика возвращается.

### 8.17. `recorder` (master-core)
- **Команды (локальные):** `recorder.start {streams, format}`, `stop`, `progress`, `saved(path)`; FFmpeg mux (`-c copy`) из потока или перекодирование; MP4/MKV.

### 8.18. `master` + `layout-groups`
- **master-core:** `AgentRegistry`, `ConnectionManager` (QUIC), `Model` (13 ПК), `EventBus`, демультиплексор медиа, `Recorder`, `Chat`, `Groups`, `RoomLayout` (JSON по `device_id`), кэш иконок; Tauri commands/events; WebCodecs-декодер в UI, xterm.js для терминала, панели «Трафик», «Файлы», «Ученики/Помощь», «Сеть», «Демо/Exhibit».
- **UI:** сетка миниатюр с иконкой активного окна/заголовком, Room Layout (drag-drop, snap, zoom), подгруппы, контекстные меню, панели.
- **Критерий:** 13 миниатюр, 2D-раскладка, группы применяются ко всем командам.

#### 8.18.1. TeaSup Конфигуратор (`configurator`, запланировано)

Из меню **Настройки** открывается отдельное окно. В основном окне Master остаются выбор компьютеров и команды управления.

| Раздел | Требования |
|---|---|
| Компьютеры | Добавить, изменить или удалить ПК. Поля: отображаемое название, обязательный «IP-адрес или имя компьютера», необязательный «MAC-адрес». |
| Подключение | Общие параметры автообнаружения и тайм-аута подключения. Ручной список работает и при отключённом автообнаружении. |
| Wake-on-LAN | Выбор сетевого интерфейса для широковещательной отправки в локальной сети. |

**Адрес.** Принимать IPv4, IPv6 без скобок или имя в локальной сети, например `192.168.1.21`, `fd00::21`, `PC-01`, `pc-01.school.lan`. Поля порта нет. Пустой адрес, URL и `PC-01:11100` отклонять с подсказкой. Если имя временно не разрешается, сохранять запись и сообщать об ошибке подключения на карточке.

**MAC.** Принимать 12 шестнадцатеричных цифр слитно или шестью парами с `:` либо `-`, сохранять в виде `02:1A:2B:3C:4D:5E`. Отклонять некорректный, нулевой, групповой и широковещательный адрес. Без MAC доступны обычные подключения, а у команды «Включить» есть пояснение «Укажите MAC-адрес в конфигураторе».

**Применение.** «Сохранить» обновляет Master без перезапуска, «Отмена» не меняет каталог. После перезапуска восстанавливаются список и параметры. При ошибке записи сохраняется предыдущая версия. Переименование не сбрасывает доверие, группы и место в классе.

**Включение.** Для выбранного ПК или группы Master отправляет magic packet даже при недоступном агенте и DNS. Результат по каждому ПК: «Пакет отправлен», «Пропущен: нет MAC» или ошибка отправки. Статус «В сети» требует ответа аутентифицированного агента. Реальное пробуждение зависит от настроек питания, сетевого адаптера и поддержки Wake-on-LAN в локальной сети.

### 8.19. Протокол (сводно)

`Envelope` (см. `TeaSup_Architecture.md` §6.2); namespace-ы: `system`, `capture`, `input`, `clipboard`, `terminal`, `usb`, `network`, `traffic`, `power`, `chat`, `demo`, `classroom`, `desktop`, `files`, `windows`, `discovery`.
Транспорт: QUIC UDP 11100; bi-stream `control` (Envelope), uni-stream `media/<id>` (MediaFrame), bi-stream `terminal/<id>`, bi-stream `files/<transfer_id>`; QUIC datagrams опционально.
IPC: named pipe `\\.\pipe\teasup-worker-<sid>-<nonce>` (SDDL SYSTEM+Admins) + shared memory ring для медиа; `IpcFrame {seq, oneof envelope|media|file_chunk}`.

---

## 9. Security (обязательные правила)

- Весь сетевой трафик — QUIC/TLS 1.3; никакого «голого» режима.
- mTLS-эквивалент: self-signed Ed25519 + pinning; `auth.hello` сверяет ключ мастера с `allowed_masters`.
- Привилегированные модули (`usb`, `network`, `traffic`, `terminal`, `power`) — только `privileged = true`; audit каждой операции.
- IPC: одноразовый токен через stdin, allow-list модулей в worker, SDDL ACL, `PIPE_REJECT_REMOTE_CLIENTS`.
- `safeJoin` для файлов, SHA-256, лимиты; запрет секретов в логах.
- Reconciler: `state.json` переиспользует блокировки после рестарта.

---

## 10. Success Criteria (V1)

- [ ] `cargo test --workspace` и `clippy -D warnings` зелёные.
- [ ] Служба устанавливается/работает как Windows Service (Session 0, SYSTEM), переживает падение.
- [ ] QUIC handshake с mutual Ed25519 pinning; недоверенный ключ отклонён.
- [ ] 13 агентов найдены discovery; сетка миниатюр работает (2–5 fps).
- [ ] CONTROL: полноразмерный поток + инъекция ввода.
- [ ] INPUT LOCK: прозрачный и opaque режимы; ограничения задокументированы.
- [ ] SYSTEM-терминал: интерактивный + mass `exec` с таблицей результатов.
- [ ] NETWORK: блок интернета с сохранением control; BLACKLIST и **WHITELIST** для сайтов и приложений; панель трафика (приложения/сайты/байты); мгновенное добавление/удаление сайта.
- [ ] FILES: раздача/сбор; `safeJoin`; SHA-256; `locked`; сортировка по ФИО.
- [ ] CLASSROOM: регистрация ФИО и «Поднять руку».
- [ ] DESKTOP: запуск приложений/URL и Co-Browse.
- [ ] WINDOWS: активное окно/иконка и закрытие окна/процесса.
- [ ] DEMO Exhibit: `Student→Master(relay)→Students`; аннотации.
- [ ] CLIPBOARD: синхронизация и блокировка.
- [ ] POWER: reboot/power_off/logoff/lock_workstation.
- [ ] ROOM LAYOUT / GROUPS: 2D-раскладка и подгруппы.
- [ ] CONFIGURATOR: каталог сохраняется после перезапуска, Master подключается по IP и имени без ввода порта, в группе пробуждаются ПК с настроенным Wake-on-LAN, остальные получают индивидуальный результат.

---

## 11. Out of Scope (Deferred → V2+)

- USB-блокировка (watchdog 3 с + eject) — P2.
- Чат класса — P2.
- Базовый Demo `Master→Students` — P2 (Exhibit входит в V1 как P1).
- Запись экранов — P2.
- Упаковка MSI/WiX/NSIS, подпись бинарников, автообновление — P2.
- Встроенные тесты/опросы учеников — далёкое будущее (низкий приоритет).
- **Не нужно:** аудиопоток, контроль печати, кейлоггер/eSafety.
- Linux-агент, миграция из Veyon.

---

## 12. Open Questions

1. Точные версии `quinn`/`rustls`/`windows`/`ffmpeg-next` на момент старта — проверить `cargo search` / `cargo add`.
2. Юридический/лицензионный выбор H.264 (OpenH264 vs libx264) и AV1 для бесплатного распространения.
3. Нужен ли `run_as_user`-режим worker в V1 или только SYSTEM-токен (по умолчанию — SYSTEM).
4. Подтверждение: V1 включает P1-модули (files/classroom/desktop/windows/exhibit/annotations/clipboard/power-session/room-layout/network-whitelist) — или стартуем с MVP и добавляем P1 по одному?
5. Объём `terminal.exec` в V1 (поддерживаемые оболочки, таймауты, отменa).
