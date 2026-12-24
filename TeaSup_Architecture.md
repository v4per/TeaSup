# TeaSup — Архитектура системы (Next-Gen Veyon)

> Входные документы: `Veyon_Audit.md` (аудит Veyon 4.11.7), `DEVELOPMENT_PLAN.md`, ТЗ.
> Платформа: **Windows 10/11 x64**, 13 ПК (12 ученических + учительский). Linux-агент не нужен. Миграция из Veyon необязательна. **Никаких драйверов ядра** — всё в user-space.

---

## 1. Что меняем по сравнению с Veyon

| Проблема Veyon 4.11.7 | Решение TeaSup |
|---|---|
| RFB/VNC + устаревшие кодеки, масштабирование кадров на сервере | **QUIC + H.264/VP8/VP9/AV1**, захват **DXGI Desktop Duplication**, аппаратное кодирование (NVENC/QSV/AMF) с SW-фолбэком |
| Канал не шифруется (RSA только на аутентификации, дальше «голый» RFB) | **Весь трафик внутри QUIC = TLS 1.3** (обязательно), mutual-аутентификация по **Ed25519** ключам через pinning сертификатов |
| Драйвер ядра **Interception** для перехвата ввода | Только user-space: **LL-хуки** (`WH_KEYBOARD_LL`/`WH_MOUSE_LL`) + `SendInput` в сессионном воркере |
| Локальный VNC-сервер (11200+sid) + VNC-прокси (11100+sid) + DES-пароль | VNC полностью убран. Захват DXGI в воркере, поток идёт напрямую через QUIC |
| Порты `+ sessionId`, отдельный сервер на сессию | Один **UDP-порт 11100** на хост; сессии маршрутизируются внутри службы |
| `FeatureWorkerManager` на localhost-TCP + процесс на каждую фичу | Один **session worker** на интерактивную сессию; IPC — именованный канал с ACL + shared memory |
| Монолитный Qt/C++ | **Rust workspace**, изолированные crate-модули с единым протоколом команд |
| Конфиг в реестре, ключи в файлах с ручными правами | TOML/JSON в `ProgramData` с ACL; приватные ключи под **DPAPI** |

---

## 2. Обзор архитектуры

```
                      Teacher PC (Master, Tauri 2)
   +-------------------------------------------------------------+
   | UI (React/TS в WebView2)                                    |
   |   grid миниатюр / окно управления / xterm.js / чат          |
   |   WebCodecs: decode H.264/VP9 -> <canvas>                   |
   +-----------------------------+-------------------------------+
   | master-core (Rust):         |                               |
   |   connection pool, discovery, directory, stream demux,      |
   |   recorder (FFmpeg mux), chat, Tauri commands/events        |
   +-----------------------------+-------------------------------+
                                 |
          QUIC (UDP 11100) + TLS 1.3 + mutual Ed25519 pinning
                                 |
   Student PC                    v
   +-------------------------------------------------------------+
   | teasup-service   (Windows Service, Session 0, SYSTEM)       |
   |   QUIC server, auth/authz, router, session manager,         |
   |   discovery responder, desired-state reconciler            |
   |   modules: mod-usb, mod-firewall, mod-traffic (ETW+DNS),    |
   |            mod-terminal(ConPTY, SYSTEM), mod-power          |
   +-----------------------------+-------------------------------+
                                 |
          local IPC: named pipe (control) + shared memory (media)
                                 |
   +-----------------------------+-------------------------------+
   | teasup-worker  (per interactive session, Session N)        |
   |   modules: mod-capture (DXGI + encode), mod-input (lock /   |
   |   inject), mod-chat (UI), mod-demo (window)                 |
   +-------------------------------------------------------------+
```

**Ключевой принцип:** только `teasup-service` слушает сеть и владеет ключами/аутентификацией. `teasup-worker` не имеет сетевого листенера и не может запрашивать привилегированные действия хоста — только сессионные команды.

---

## 3. Процессы и границы доверия

### 3.1. `teasup-service` — привилегированная служба (Session 0, SYSTEM)

- Бинарник `teasup-service.exe`, имя службы `TeaSupService`, `LocalSystem`, автозапуск, recovery в SCM (перезапуск при падении).
- Привилегии: `SE_ASSIGNPRIMARYTOKEN_NAME`, `SE_INCREASE_QUOTA_NAME` (запуск воркеров по сессиям), `SeShutdownPrivilege` (питание), доступ к HKLM и брандмауэру.
- Отвечает за:
  - QUIC-сервер (один UDP-порт), TLS 1.3, проверку ключа мастера, allow-list;
  - авторизацию по модулям/действиям, маршрутизацию команд воркеру/локальным модулям;
  - обнаружение сессий (WTS), запуск/надзор воркеров, per-session IPC;
  - discovery (mDNS + broadcast);
   - host-level модули: `mod-usb`, `mod-firewall`, `mod-traffic`, `mod-terminal`, `mod-power`;
  - watchdog-и (USBSTOR каждые 3 с) и reconciliation желаемого состояния (блокировки переживают перезапуск службы).
- Конфиг: `C:\ProgramData\TeaSup\service.toml`, ключи `...\keys\` (ACL: SYSTEM + Administrators), лог `...\logs\`.
- **Не делает:** не захватывает экран, не ставит хуки, не показывает окна.

### 3.2. `teasup-worker` — сессионный воркер (Session N)

- Запускается службой на каждую интерактивную сессию (WTS logon / смена сессии) и завершается при logoff; при падении перезапускается службой.
- **Идентичность по умолчанию:** токен winlogon сессии (SYSTEM-в-сессии) — как `veyon-server` в Veyon. Причины: доступ к DXGI-дупликации рабочего стола, LL-хуки на всю сессию (включая приложения повышенной целостности), защита от завершения учеником через Диспетчер задач. Это **не** привилегированная служба: нет сети, IPC allow-list только сессионные модули, никаких host-команд.
- Альтернативный режим `run_as_user = true` (токен пользователя) — если политика требует наименьших привилегий; тогда ученик может завершить воркер (служба перезапустит), покрытие elevated-окон хуками ниже. Зафиксировано как настройка.
- Аргументы: `--session-id N --pipe <name>`; одноразовый токен IPC — через **stdin** (наследуемый pipe), не через командную строку/окружение.
- Модули: `mod-capture` (DXGI + кодек), `mod-input` (прозрачная/полная блокировка, инъекция), `mod-chat`, `mod-demo`.

### 3.3. `master` — рабочее место учителя

- Tauri 2: UI на React/TS (WebView2) + ядро `master-core` на Rust. Работает от обычного пользователя (без админа).
- Хранит ключ мастера в `%APPDATA%\TeaSup\master.key` (DPAPI, user scope), список агентов и их ключи (TOFU/pinning), историю чата, записи.

### 3.4. Таблица «модуль → процесс»

| Модуль | Процесс | Назначение |
|---|---|---|
| `capture` | worker | DXGI-захват, кодирование видео (monitor / control) |
| `input` | worker | блокировка ввода (LL-хуки), инъекция мыши/клавиатуры |
| `clipboard` | worker (+service) | синхронизация текста/PNG в `CONTROL`, блокировка в учебном режиме |
| `chat` | worker (+service) | окно чата, объявления, ответы ученика |
| `demo` | worker (+master-core) | `Master→Students` и **Exhibit** `Student→Master(relay)→Students`, аннотации |
| `classroom` | worker (+service) | регистрация ФИО, «Поднять руку» (запрос помощи) |
| `desktop` | worker | быстрый запуск приложений/ссылок, Co-Browse |
| `files` | service + worker | раздача/сбор работ: потоки `files/<id>` в service, ФС — в worker |
| `windows` | worker (+service) | активное окно/иконка, список, закрытие окна/процесса |
| `usb` | service | USBSTOR watchdog (3 с) + eject через SetupAPI |
| `firewall` | service | блок интернета, чёрные/белые списки сайтов и приложений, DNS-прокси |
| `traffic` | service | сбор трафика по ПК: приложения + домены/сайты (ETW + DNS-прокси + socket→PID), учёт байт, история |
| `terminal` | service | ConPTY-сессии **на уровне SYSTEM**, массовый `exec` скриптов |
| `power` | service (+worker) | выключение/перезагрузка, `logoff`, `lock_workstation` |
| `discovery` | service | mDNS + UDP broadcast |
| `recorder` | master-core | запись потока в MP4/MKV (FFmpeg) |
| `groups` / `layout` | master-core | подгруппы ПК и 2D-схема рассадки (виджеты мастера, протокол не нужен) |

---

## 4. Rust workspace

```
E:\TeaSup\
├─ Cargo.toml                # [workspace] members = ["crates/*", "crates/modules/*"]
├─ rust-toolchain.toml       # stable, x86_64-pc-windows-msvc
├─ proto/                    # teasup/v1/*.proto
├─ crates/
│  ├─ common/                # config, tracing, error, ids, constants
│  ├─ crypto/                # Ed25519 identity, rcgen cert, pinned verifier, DPAPI
│  ├─ protocol/              # prost (build.rs), Envelope, IpcFrame, module/action consts
│  ├─ transport/             # quinn endpoint, rustls config, connection registry, framing
│  ├─ ipc/                   # named-pipe codec, shared-memory ring, ACL helpers
│  ├─ capture/               # DXGI Desktop Duplication (worker + master demo)
│  ├─ video/                 # Encoder/Decoder traits, FFmpeg (hw+sw), bitrate control
│  ├─ modules/
│  │  ├─ mod-usb/
│  │  ├─ mod-firewall/
│  │  ├─ mod-traffic/
│  │  ├─ mod-terminal/
│  │  ├─ mod-power/
│  │  ├─ mod-input/
│  │  ├─ mod-clipboard/
│  │  ├─ mod-chat/
│  │  ├─ mod-classroom/
│  │  ├─ mod-desktop/
│  │  ├─ mod-files/
│  │  ├─ mod-windows/
│  │  └─ mod-demo/
│  ├─ service/               # teasup-service binary
│  ├─ worker/                # teasup-worker binary
│  ├─ master-core/           # логика мастера (без UI)
│  ├─ master/                # Tauri 2 src-tauri binary
│  └─ cli/                   # teasup-cli (ключи, конфиг, диагностика)
├─ ui/                       # React/TS + Vite
├─ tests/                    # e2e (VM/стенд)
├─ installer/                # WiX/NSIS + манифест службы
└─ docs/                     # ADR, протокол, безопасность
```

### 4.1. Граф зависимостей

```
common <- crypto <- transport <- service
common <- protocol <- transport
common <- protocol <- ipc <- service, worker
protocol, ipc <- modules/*  (trait Module)
video <- capture, modules/capture? -> входит в worker
service  = transport + ipc + mod-usb + mod-firewall + mod-traffic + mod-terminal + mod-power + mod-files(net) + mod-clipboard(routing) + mod-windows(kill)
worker   = ipc + capture + video + mod-input + mod-clipboard + mod-chat + mod-demo + mod-classroom + mod-desktop + mod-files(fs) + mod-windows + mod-power(lock)
master-core = transport + protocol + capture + video + groups + layout
master   = master-core (Tauri commands/events)
cli      = common + crypto + protocol
```

### 4.2. Роли крейтов (кратко)

- **common**: загрузка `service.toml`/`worker.toml`/`master.toml`, инициализация `tracing`, типы ошибок (`thiserror`), `DeviceId`, `SessionId`, версии протокола.
- **crypto**: генерация Ed25519-идентичности, self-signed X.509 (`rcgen`), rustls-верификаторы с pinning по SPKI/публичному ключу, DPAPI-обёртка для приватного ключа, fingerprint (SHA-256).
- **protocol**: `prost`-сообщения, константы namespace/action, `Envelope`, `IpcFrame`, кодек фреймов (u32 BE длина + bytes), лимиты (control ≤ 256 КиБ, media/files chunk ≤ 4 МиБ).
- **transport**: QUIC-эндпоинты (server/client), TLS 1.3, аутентификация по ключам, accept/connect, реестр соединений, потоки `control`/`media/<id>`/`terminal/<id>`/`files/<transfer_id>`, datagrams.
- **ipc**: сервер/клиент именованных каналов `tokio::net::windows::named_pipe`, ACL (SDDL: SYSTEM + Administrators), кодек `IpcFrame`, shared-memory ring buffer для медиа, протокол первого кадра (`ipc.hello` с токеном).
- **capture**: `IDXGIOutputDuplication`, обработка `DXGI_ERROR_ACCESS_LOST`, мультимонитор, конвертация BGRA→NV12/I420.
- **video**: trait `Encoder`/`Decoder`; реализации через FFmpeg (`ffmpeg-next`/bindings): H.264 (OpenH264/libx264 SW; NVENC/QSV/AMF HW), VP8/VP9 (libvpx), AV1 (SVT-AV1, позже); контроллер битрейта/FPS.
- **service/worker**: бинарники + `ModuleManager` (регистрация модулей, роутинг, жизненный цикл).
- **master-core**: пул QUIC-соединений, discovery-listener, модель класса, демультиплексор медиа, запись, чат, таблица результатов `exec`, **подгруппы** и **2D-схема рассадки** (Room Layout), навигация Co-Browse, очередь запросов помощи, кэш иконок окон.
- **master**: Tauri-команды/события, связывание `master-core` с UI (включая передачу кодированных кадров в WebCodecs).

### 4.3. Контракт модуля

```rust
#[async_trait::async_trait]
pub trait AgentModule: Send + Sync {
    fn name(&self) -> &'static str;                 // namespace: "usb", "capture", ...
    fn actions(&self) -> &'static [&'static str];   // допустимые action
    async fn handle(
        &self,
        ctx: ModuleCtx,          // доступ к IPC-потоку, событиям, состоянию
        req: Request,            // request_id, payload (prost Any)
    ) -> Result<Response>;
    async fn on_shutdown(&self, ctx: ModuleCtx) {}
}
```

`ModuleManager` в `service` и `worker` строит таблицу `(module, action) -> handler`, проверяет allow-list (в worker — только сессионные модули; в service — всё, что разрешено мастеру), логирует audit-событие для привилегированных действий.

---

## 5. IPC служба ↔ воркер

### 5.1. Запуск и жизненный цикл

1. Служба подписывается на WTS-события (или опрашивает `WTSEnumerateSessions` раз в 2 с) и находит интерактивную сессию.
2. Создаёт одноразовый named pipe `\\.\pipe\teasup-worker-<sessionId>-<nonce>` с дескриптором безопасности (SYSTEM + Administrators, `PIPE_REJECT_REMOTE_CLIENTS`).
3. Запускает `teasup-worker.exe --session-id N --pipe <name>` в сессии через `CreateProcessAsUser` с токеном winlogon (или `WTSQueryUserToken` при `run_as_user`), `lpDesktop = "winsta0\\default"`, наследуя stdin-pipe для токена.
4. Воркер читает строку токена из stdin и шлёт первым IPC-фреймом `ipc.hello {session_id, token, pid}`; служба сверяет токен и `ProcessId` сессии, помечает соединение установленным.
5. Служба — инициатор всех команд; воркер может слать только события (статусы, кадры, вывод чата).
6. При logoff/смене сессии служба шлёт `ipc.shutdown` и завершает процесс; при падении воркера — перезапуск (таймаут 30 с на аутентификацию, как в Veyon, но без TCP).

### 5.2. Транспорт и фрейминг

- **Управление:** именованный канал (message mode / stream с длиной): кадр = `u32 BE length` + `IpcFrame` (Protobuf). Максимум 256 КиБ для control.
- **Медиа (видео):** два варианта:
  - MVP: те же каналы, кадры `IpcFrame.media` до 4 МиБ (просто, копирование невелико при 2–5 Мбит/с).
  - Оптимизация: кольцевой буфер в `Local\teasup-media-<sessionId>-<streamId>` (файл-маппинг), слоты фиксированного размера; по пайпу идут только уведомления `media.ready {slot, len, keyframe, pts}`. Служба читает слот и отправляет по QUIC, затем возвращает слот через `media.release`.
- **Порядок:** control и media делят один пайп или два (control — отдельный, media — отдельный) — рекомендуется **два канала**, чтобы кадры не задерживали RPC.

### 5.3. Схема IPC-фрейма (proto)

```proto
message IpcFrame {
  uint64 seq = 1;
  oneof body {
    teasup.v1.Envelope envelope = 2;  // control: command / response / event
    MediaFrame media = 3;             // video packet
  }
}

message MediaFrame {
  string stream_id = 1;
  bytes data = 2;          // закодированный кадр/фрагмент (Annex-B)
  bool keyframe = 3;
  int64 pts_us = 4;
  uint32 width = 5;
  uint32 height = 6;
}
```

### 5.4. Безопасность IPC

- Канал создаётся службой с явным SDDL; воркер не может открыть чужие каналы.
- Токен одноразовый, живёт до установления соединения.
- **Allow-list**: воркер принимает только сессионные модули (`capture`, `input`, `chat`, `demo`) — запрос `usb.*`/`firewall.*` отклоняется.
- Воркер не имеет сетевого доступа; сеть только у службы.
- Аудит: все привилегированные действия (USB, firewall, terminal, power) пишутся в `audit.log`.

---

## 6. Сетевой протокол

### 6.1. Транспорт: QUIC + TLS 1.3 (обязательно)

- `quinn` (QUIC v1) поверх UDP **11100** (настраивается). TLS 1.3 встроен в QUIC — отдельного «голого» режима нет.
- **Взаимная аутентификация:** у службы и у мастера свои self-signed X.509 с **Ed25519** ключами. Кастомные `ServerCertVerifier`/`ClientCertVerifier` в rustls проверяют, что публичный ключ пира совпадает с ожидаемым (pinning по SPKI), цепочка CA не требуется.
- После TLS-рукопожатия — прикладной `auth.hello {device_id, role, protocol_version, capabilities}`; служба сверяет `master_pubkey` с allow-list.
- **Почему QUIC, а не TCP+TLS:** один порт и одно соединение с мультиплексированием потоков (control, media, terminal, chat), встроенные TLS 1.3, **datagrams** для видео с низкой задержкой, 0-RTT переподключение. Фолбэк TCP/TLS — только если UDP в сети заблокирован (не в MVP).

### 6.2. Формат протокола команд: `Envelope`

```proto
syntax = "proto3";
package teasup.v1;
import "google/protobuf/any.proto";

message Envelope {
  uint32 protocol_version = 1;   // 1
  string request_id = 2;         // UUID запроса
  string module = 3;             // "capture", "input", "usb", "network", ...
  string action = 4;             // "start", "lock", "set_blocked", ...
  oneof body {
    Request  request  = 5;
    Response response = 6;
    Event    event    = 7;
  }
  map<string, string> meta = 8;  // trace_id, session_id, deadline_ms
}

message Request  { google.protobuf.Any payload = 1; }
message Response { int32 code = 1; string message = 2; google.protobuf.Any payload = 3; }
message Event    { uint64 seq = 1; google.protobuf.Any payload = 2; }
```

- `Request/Response` — RPC (команды); `Event` — асинхронные уведомления и стримы статусов.
- Видео/терминал/чат-потоки идут отдельными QUIC-потоками (см. 6.4) с теми же `MediaFrame`/`TerminalFrame`.
- Расширение — новым `module/action` и новым типами в `proto/teasup/v1/`, без изменения конверта.

### 6.3. Namespace-ы команд

| module | action | Где | Payload (пример) |
|---|---|---|---|
| `system` | `ping`, `info`, `sessions` | service | — / `{version, hostname, session_id, user}` |
| `capture` | `start`, `stop`, `update`, `monitors` | worker | `{stream_id, mode: MONITOR\|CONTROL\|DEMO, max_width, max_fps, codec, auto}` |
| `input` | `lock`, `unlock`, `inject`, `state` | worker | `{mode: TRANSPARENT\|OPAQUE}`; `inject {kind, key/code, x, y, button}` |
| `clipboard` | `set`, `get`, `set_blocked`, `sync_config` | worker (+service) | `{mime: text\|image/png, data, seq}`; `{blocked: bool}`; events `clipboard.changed` |
| `terminal` | `open`, `write`, `resize`, `close`, `exec` | service | `{shell, cols, rows}` (всегда SYSTEM); `exec {script, timeout}` |
| `usb` | `set_blocked`, `eject`, `status` | service | `{blocked: bool}` |
| `network` | `block_internet`, **`set_filter_mode`**, `set_app_rules`, `set_domain_filter`, `block_domain`, `unblock_domain`, `block_app`, `unblock_app`, `status` | service | `{blocked, allow_master}`; **`{mode: BLACKLIST\|WHITELIST}`** (режим «только белые списки»); `{mode: ALLOW\|DENY, domains[]}`; `{domain}`; `{path_or_name}` |
| `traffic` | `watch` (подписка), `snapshot`, `clear`, `history` | service | `{interval_ms, top_n}`; события `traffic.flow`, `traffic.summary` (приложение, домен/IP, байты, время) |
| `power` | `reboot`, `power_off`, `logoff`, `lock_workstation` | service (+worker) | `{delay_sec}`; `logoff {session_id?, force, delay_sec}`; `lock_workstation {}` |
| `chat` | `send`, `broadcast` | worker | `{text, target?}` |
| `demo` | `show`, `hide`, `pause`, `resume`, `switch_source`, `annotate`, `clear_annotations` | worker (+master-core) | `{stream_id, fullscreen}`; Exhibit `{source: MASTER\|STUDENT, student_uid}`; `annotate {strokes[], color, width, clear}` |
| `classroom` | `register_prompt`, `register_submit`, `help_request`, `help_clear`, `set_display_name` | worker (+service) | `{lock_input?: bool}`; `{name}`; `{text?}` |
| `desktop` | `launch_app`, `open_url`, `cobrowse_apply`, `presets` | worker | `{path_or_preset, args}`; `{url}`; `{urls[], allow_only_domain?: bool}` |
| `files` | `distribute`, `collect`, `cancel`, `retry`, `status` | service + worker | `{transfer_id, files[], dest_dir, conflict: OVERWRITE\|RENAME\|SKIP, open_after}`; `{transfer_id, pattern, recursive, exclude[], dest_folder}`; поток `files/<transfer_id>` + события `files.progress`, `files.result` |
| `windows` | `list`, `close`, `kill`, `get_icon`, `foreground` | worker (+service) | `{pid, hwnd}`; `kill {pid}` (service/worker); иконка `{exe_path}` → PNG; событие `windows.foreground_changed {pid, exe_name, window_title, icon_hash}` |
| `discovery` | (события) | service | `{id, name, port, fingerprint, version}` |

Пример payload-сообщения:

```proto
message StreamStartRequest {
  string stream_id = 1;
  enum Mode { MONITOR = 0; CONTROL = 1; }
  Mode mode = 2;
  uint32 max_width = 3;
  uint32 max_fps = 4;
  string codec = 5;      // auto | h264 | vp9 | av1
  bool auto = 6;
}
message StreamStartResponse { uint32 width = 1; uint32 height = 2; string codec = 3; double fps = 4; }
```

### 6.4. Мультиплексирование

На одном QUIC-соединении:
- **bi-stream `control`** — `Envelope` (RPC, события).
- **uni-stream `media/<stream_id>`** — `MediaFrame` (видео) с ограничением очереди (дропать старые кадры, не копить).
- **bi-stream `terminal/<stream_id>`** — ввод/вывод ConPTY (`TerminalFrame: id, data`).
- **bi-stream `files/<transfer_id>`** — бинарные потоки раздачи/сбора работ (чанки `FileChunk {offset, data, sha256_final?}`), отдельно от `control`/видео, чтобы не блокировать их; протокол: `files.begin` → чанки → `files.end` (+ SHA-256).
- **QUIC datagrams** — опция для видео в control-режиме (низкая задержка, без HOL-blocking); MVP — uni-stream.

### 6.5. Порты

| Назначение | Порт | Кто |
|---|---|---|
| QUIC (control + media + terminal) | UDP **11100** | service |
| mDNS | UDP 5353 | service/master |
| UDP broadcast discovery | UDP **11300** | service/master |
| Wake-on-LAN (мастер → ПК) | UDP 9 broadcast | master |
| IPC | named pipes | service ↔ worker |

---

## 7. Безопасность

### 7.1. Ключи и идентичность

- При установке агент генерирует Ed25519 пару; приватный ключ — `ProgramData\TeaSup\keys\agent.key` под DPAPI (machine scope) + ACL SYSTEM/Administrators; публичный — в `agent.pub`, fingerprint (SHA-256) — в mDNS TXT.
- Мастер: ключ в `%APPDATA%\TeaSup\master.key` (DPAPI user scope); публичный ключ распространяется админом через конфиг/CLI.
- **Pinning:** служба принимает только мастеров из `allowed_masters` (список `name + pubkey`); мастер пиннит pubkey агента (TOFU при первом подключении + подтверждение fingerprint; либо импорт ключа, выданного админом). Опционально — режим Logon (учётные данные Windows, как в Veyon) как альтернатива ключу.
- `teasup-cli` умеет `keygen`, `export`, `import`, `trust`.

### 7.2. Поток аутентификации

1. QUIC-рукопожатие: TLS 1.3, взаимная проверка сертификатов по pinning Ed25519 (без CA).
2. `auth.hello` от мастера → `{device_id, protocol_version, capabilities}`.
3. Служба проверяет pubkey мастера в allow-list; при успехе — `auth.ok {agent_id, agent_version, session_list, permissions}`; иначе закрывает соединение с кодом `AUTH_DENIED`.
4. Для привилегированных модулей (`usb`, `firewall`, `traffic`, `terminal`, `power`) — отдельный флаг `privileged` у записи мастера (по умолчанию: только просмотр/управление, без host-модулей).

### 7.3. Авторизация

- Правила `AccessControl` в `service.toml`: `[[masters]] name = "teacher" pubkey = "..." privileged = true`.
- Дополнительно: `allow_modules`, `allow_actions` (по желанию) — проверка перед диспетчеризацией.
- Аудит: кто, когда, что запросил (особенно USB/firewall/traffic/terminal/power), результат.

### 7.4. Защита от обхода

- Служба — `SYSTEM`, автозапуск, recovery; воркер перезапускается, если его убили; желаемое состояние (`usb.blocked`, `input.locked`, `network.blocked`) хранится в `state.json` и применяется заново при старте (reconciliation).
- **USB watchdog**: таймер каждые 3 с перепроверяет `USBSTOR\Start=4` и восстанавливает (ТЗ).
- Конфиг/ключи — только SYSTEM/Administrators; воркер не имеет сети.
- Никаких драйверов ядра — ограничения честно документируются (§8.2).

### 7.5. Ограничения user-space (без драйверов)

- Прозрачная блокировка ввода не перехватывает **secure desktop** (Ctrl+Alt+Del, UAC, экран входа) — это принципиально без драйвера.
- DNS-фильтрация обходится через DoH/DoT/прямые IP — блокируем известные порты/эндпоинты частично.
- Elevated-окна: при воркере с SYSTEM-токеном покрываются; при `run_as_user` — нет.

---

## 8. Модули и реализация

### 8.1. Видео (capture + video)

- **Захват (worker, `capture`):** `IDXGIOutputDuplication` на каждый монитор; `AcquireNextFrame` → staging-текстура → BGRA; обработка `DXGI_ERROR_ACCESS_LOST` (смена разрешения/сессии) с переинициализацией; мультимонитор — отдельный поток на output.
- **Кодирование (worker, `video`):** `Encoder` по выбору: H.264 (SW: OpenH264/libx264; HW: NVENC/QSV/AMF через FFmpeg), VP8/VP9 (libvpx), AV1 (SVT-AV1, позже). На старте — автодетект доступного HW, фолбэк на SW.
- **Режимы:**
  - `MONITOR` — сетка: 2–5 fps, downscale до 320–640 px, низкий битрейт (300–800 кбит/с), ключевой кадр раз в N с.
  - `CONTROL` — удалённое управление: 15–30 fps, до нативного/1920 px, адаптивный битрейт.
  - `DEMO` — мастер захватывает свой экран (тот же `capture`/`video` в master-core), шлёт поток каждому выбранному агенту; воркер (`mod-demo`) декодирует FFmpeg и показывает окно/fullscreen.
- **Адаптация:** мастер шлёт `stream.stats {rtt_ms, loss, recv_fps, decode_ms}`; воркер меняет битрейт/fps/разрешение (контроллер в `video`).
- **Декодирование на мастере:** основной путь — **WebCodecs** в WebView2 (H.264/VP9/AV1, GPU), кадр рисуется в `<canvas>` грида; фолбэк — FFmpeg SW-decode в `master-core` с передачей RGBA.

### 8.2. Блокировка ввода и инъекция (`input`, worker)

- **Прозрачная блокировка:** поток с message-pump ставит `SetWindowsHookEx(WH_KEYBOARD_LL)` и `WH_MOUSE_LL`; hook-процедура пропускает события с флагом `LLKHF_INJECTED`/`LLMHF_INJECTED` (чтобы учитель мог управлять) и «съедает» физический ввод (`return 1`). Окно не показывается — экран остаётся видимым.
- **Полная блокировка:** topmost borderless-окно на все мониторы (нативный Win32/GDI, надпись «Экран заблокирован») + те же хуки; подавление Win/Alt+Tab через хуки.
- **Инъекция:** `SendInput` (скан-коды клавиш, абсолютные координаты мыши, кнопки) по команде `input.inject`; координаты пересчитываются из размера кадра в виртуальный экран.
- **Восстановление:** состояние `input.locked` хранится в службе; при перезапуске воркера блокировка переустанавливается; при завершении процесса хуки снимаются ОС автоматически.
- **Ограничения:** secure desktop / Ctrl+Alt+Del не блокируются (без драйвера), при `run_as_user` — не покрываются elevated-окна.

### 8.3. Терминал и массовые скрипты (`terminal`, service — уровень SYSTEM)

- **ConPTY:** `CreatePseudoConsole` + `CreateProcessW` с `PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE` для `powershell.exe` / `cmd.exe`.
- **Всегда на уровне системы (SYSTEM):** служба (`Session 0`, `LocalSystem`) запускает shell с **токеном службы** — полный административный доступ к компьютеру. Никакого `WTSQueryUserToken` / `run_as_user` для терминала нет (соответствует требованию «терминал на уровне системы» и аналогии с Veyon `UserSessionControl`/`PowerControl` уровня Service).
  - Псевдоконсоль создаётся в службе; `CreateProcessW` для `conhost.exe`/shell выполняется с `lpDesktop = "winsta0\\default"` при необходимости, но права — SYSTEM. Для доступа к рабочему столу ученика (если нужно визуальное окно) используется отдельный сессионный хелпер; по умолчанию терминал — headless-сессия службы.
  - Рабочая директория — `System32`; окружение не наследует пользовательские переменные (санитизация, как `LinuxSessionEnvironment` в Veyon, но для Windows Service).
- Поток: служба читает pipe вывода → `terminal.output` (bi-stream/события), мастер шлёт `terminal.write`, `terminal.resize` (`ResizePseudoConsole`), `terminal.close`.
- **Массовый запуск:** `terminal.exec {shell, script, timeout}` — одноразовый PowerShell/CMD от SYSTEM, сбор `stdout`/`stderr`/`exit code` в ответе; мастер агрегирует таблицу по 13 ПК (пул, таймауты, отмена).
- **Безопасность:** терминал — привилегированная операция; доступ только мастерам с `privileged = true`; каждое открытие/команда/`exec` пишется в `audit.log` (кто, время, команда-хэш, exit code). Опционально — подтверждение учителем и режим read-only.
- Несколько сессий: каждая — свой `stream_id`; при закрытии/таймауте процесс завершается.

### 8.4. USB (`usb`, service)

- Блокировка: `HKLM\SYSTEM\CurrentControlSet\Services\USBSTOR\Start` DWORD: `4` — запрет, `3` — разрешить.
- **Watchdog:** `tokio::time::interval(3s)` в службе при `blocked=true`; читает значение, при отклонении пишет `4` и фиксирует событие tamper в audit. Состояние хранится в `state.json`.
- Извлечение уже подключённых: SetupAPI (`SetupDiGetClassDevs(&GUID_DEVINTERFACE_DISK)` / `GUID_DEVCLASS_USB`, `SetupDiEnumDeviceInfo`, `CM_Request_Device_EjectW` или `DIF_REMOVE`), только съёмные USB-накопители.
- Медиа (доп.): микрофон — Core Audio `IAudioEndpointVolume::SetMute`, камера — SetupAPI `DIF_PROPERTYCHANGE` disable/enable.

### 8.5. Интернет, контроль трафика и веб-фильтрация (`firewall` + `traffic`, service)

**Блокировка и правила (модуль `firewall`):**
- **Полная блокировка:** `INetFwPolicy2` (COM, правило-группа `TeaSup-Block`): block all outbound for all profiles + allow loopback + allow UDP 11100 к `LocalSubnet` (control-канал мастера) + allow ответных пакетов. Снимается атомарно.
- **Приложения/порты:** правила по `ApplicationName` (`.exe`) / `LocalPort` / `RemotePort`; при нехватке `INetFwPolicy2` — WFP-фильтры (`FwpmFilterAdd`).
- **Домены:** лёгкий DNS-прокси в службе на `127.0.0.1:53` (UDP+TCP): фильтр по allow/deny спискам, пересылка разрешённых на системный DNS; правило брандмауэра, блокирующее прямой DNS (53) и DoT (853) наружу, чтобы клиенты шли через прокси. Ограничение: DoH/прямые IP — частично.
- **Режим «только белые списки» (`network.set_filter_mode`):** `mode = WHITELIST` — действует **и для сайтов, и для приложений**: DNS-прокси разрешает резолв только доменов из `domain_allowlist` (остальное → NXDOMAIN), а брандмауэр применяет default-deny и разрешает исходящий трафик только `.exe` из `app_allowlist` (плюс loopback, control-канал мастера UDP 11100 и системный DNS-прокси). `mode = BLACKLIST` (по умолчанию) — прежнее поведение: запрет только перечисленного (чёрные списки). Переключение глобальное/по ПК; при включении WHITELIST пустые списки не блокируют всё — пустой allow-list означает «ничего не разрешено» только после явного подтверждения, иначе режим не активируется (защита от самоблокировки). Состояние и списки хранятся в `state.json`, переживают перезапуск; UI мастера показывает активный режим на вкладке «Сеть» и на панели «Трафик».
- **Белые/чёрные списки:** `set_domain_filter {mode: ALLOW\|DENY, domains[]}` (или единый `domain_allowlist`/`domain_denylist`), `block_domain`/`unblock_domain`, `block_app`/`unblock_app`, `set_app_rules`.
- Команды: `network.block_internet`, `network.set_filter_mode`, `network.set_app_rules`, `network.set_domain_filter`, `network.block_domain`, `network.unblock_domain`, `network.block_app`, `network.unblock_app`, `network.status`.

**Мониторинг трафика по каждому ПК (модуль `traffic`, служба SYSTEM):** цель — показывать **какие приложения и какие сайты/домены используют ученики**, с объёмом трафика, и давать учителю мгновенно править чёрный список сайтов.

- **Источники данных:**
  1. **DNS-прокси** (уже в службе) — единственный достоверный источник «сайт↔IP»: логирует `qname → IP`, время, клиента; по deny/allow-спискам решает блокировать (NXDOMAIN) или пропустить.
  2. **ETW** (`Microsoft-Windows-Kernel-Network` / `Microsoft-Windows-TCPIP` / DNS-Client events) — потоки TCP/UDP: PID, локальный/удалённый адрес+порт, байты; привязка **сокет → PID → имя процесса** через `GetExtendedTcpTable`/`GetExtendedUdpTable` (`iphlpapi`) с периодическим срезом, чтобы сопоставлять IP потока с процессом.
  3. **DNS-ответы**: сопоставление IP → домен из кэша DNS-прокси, чтобы в UI показывать сайт, а не только IP.
  4. **Счётчики байт** по процессам — ETW-события или `GetPerTcpConnectionEStats`/`GetPerTcp6ConnectionEStats` (для активных потоков).
- **Модель данных (на агента):** `Flow { pid, process_name, process_path, remote_ip, remote_port, domain?, bytes_sent, bytes_recv, first_seen, last_seen, protocol }`; агрегат `traffic.summary` с периодичностью (например, 1 раз в 2–5 с) и топ-N по байтам. Хранение — кольцевой буфер/история за сессию (в памяти службы, опционально в `traffic.json`).
- **События/команды:** `traffic.watch {interval_ms, top_n, include_domains}` — подписка мастера; `traffic.snapshot` — срез сейчас; `traffic.clear`; события `traffic.flow` (инкремент по потоку) и `traffic.summary` (топ приложений/доменов).
- **На мастере (визуализация):** отдельная панель «Трафик» для выбранного ПК и для всего класса:
  - **таблица по приложениям** (exe/иконка, байты ↑/↓, активные соединения, процесс-путь);
  - **таблица по сайтам/доменам** (домен, IP, байты, приложение-инициатор, время);
  - **живые графики** (гистограмма/линия трафика по времени), топ-N, сводка по классу;
  - **быстрые действия прямо из строки:** «В чёрный список» / «Из чёрного списка» → `network.block_domain` / `network.unblock_domain` → мгновенно применяется на агенте (DNS-прокси + правило брандмауэра для IP); «заблокировать приложение» → `network.set_app_rules`.
- **Мгновенное управление чёрным списком:** `network.block_domain {domain}` / `network.unblock_domain {domain}` (плюс массовые `set_domain_filter`). Изменения применяются в службе немедленно (перезагрузка правил DNS-прокси + обновление брандмауэра), состояние сохраняется в `state.json` и переживает перезапуск. Для «липких» доменов (CDN/несколько IP) блокируем **домен** в DNS-прокси (все резолвы → NXDOMAIN) и, при необходимости, известные IP.
- **Ограничения (честно):** ETW даёт потоки/IP/байты, но не всегда надёжно связывает соединение с процессом (краткоживущие соединения, NAT); DNS-прокси видит домены только для трафика, идущего через него; DoH/DoT/прямые IP обходят DNS-фильтр (частично блокируем DoT/известные DoH-эндпоинты). Мониторинг — по запросу учителя (watch), чтобы не грузить 13 ПК постоянно.

### 8.6. Питание (`power`, service)

- `InitiateSystemShutdownExW` (перезагрузка/выключение) с включением `SeShutdownPrivilege`; задержка/таймаут.
- Wake-on-LAN — на стороне **мастера** (magic packet UDP broadcast:9), не службы.

### 8.7. Чат (`chat`, worker + routing в service)

- `chat.send {target?, text}` (адресно/всем) → служба маршрутизирует нужным воркерам; воркер показывает нативное окно/тост на рабочем столе ученика; ответ ученика → `chat.message` event → master.
- Объявление всему классу — broadcast по списку выбранных агентов.

### 8.8. Demo (`demo`, worker)

- Мастер выбирает источник (свой экран), запускает локальный захват+энкод, шлёт `demo.show {stream_id, fullscreen}` выбранным агентам и media-поток через службу → воркер декодирует и показывает окно/полный экран (native Win32). Для 13 ПК — прямые unicast-потоки от мастера; ретранслятор/мультикаст — оптимизация позже.

### 8.9. Запись экранов (`recorder`, master-core)

- Запись **на мастере** из уже получаемого закодированного потока (без перекодирования: FFmpeg muxer, `-c copy`, MP4/MKV), либо декодирование+энкод для произвольного формата. Формат/путь/старт-стоп — UI.

### 8.10. Автообнаружение (`discovery`, service)

- **mDNS:** сервис advertise `_teasup._udp.local.` с TXT `{id, ver, port, fp}`; мастер browse через `mdns-sd`.
- **Broadcast fallback:** UDP 11300: мастер шлёт `TEASUP?`, сервис отвечает unicast JSON.
- Мастер кэширует по `device_id`, обновляет IP при DHCP; фингерпринт из discovery используется для pinning.

### 8.11. Master (`master-core` + Tauri UI)

**Конфигуратор (проектное решение, T9a–T9b).** Отдельное окно Tauri редактирует каталог и общие параметры через команды `master-core`. Главное окно получает обновления через события и показывает сохранённые ПК даже без discovery. Каталог хранится в профиле пользователя Windows, запись атомарная. Состояние онлайн и текущие соединения в файл не попадают.

- Хранить исходный IP или имя отдельно от отображаемой подписи. При подключении и переподключении асинхронно разрешать имя, добавлять штатный порт QUIC (UDP 11100) внутри клиента. При смене адреса закрывать старое соединение и сбрасывать его кэш.
- Привязку к `device_id`, группам и схеме класса сохранять при переименовании. Discovery предлагает найденные ПК, не заменяет ручные настройки и не создаёт дубликат известного устройства. Имя, IP и MAC не подтверждают доверие. Проверка ключа обязательна и при смене IP.
- Wake-on-LAN выполняет Master через выбранный LAN-интерфейс (UDP broadcast, порт 9). Для отправки нужен только MAC устройства. Ожидание ответа агента — отдельный этап после отправки.

- `AgentRegistry`, `ConnectionManager` (QUIC-клиент на агента), `Model` (13 ПК), `EventBus`; команды UI → Tauri commands → `Envelope`; события → Tauri events.
- Сетка миниатюр: 13 `VideoDecoder` (WebCodecs) → `<canvas>`; плавное уменьшение при потере кадров.
- Окно управления: полноразмерный поток + отправка `input.inject`; панель инструментов: блокировка, питание, терминал, чат, демо, устройства, сеть, запись.
- **Панель «Трафик»** (по каждому ПК и сводно по классу): таблица приложений (exe/иконка, байты ↑/↓, соединения), таблица сайтов/доменов (домен, IP, байты, приложение-инициатор), гистограммы/линии по времени, топ-N; кнопки «в чёрный список» / «из чёрного списка» прямо из строки (`network.block_domain` / `unblock_domain`) → мгновенное применение на агенте.
- `exec`-таблица: ПК / статус / exit code / stdout / stderr / время.

### 8.12. Раздача и сбор работ (`files`, service + worker)

- **Разделение ролей:** служба (`SYSTEM`, Session 0) принимает/отправляет бинарные потоки по отдельному QUIC-стриму `files/<transfer_id>` (не блокирует `control`/видео); операции с ФС (`%USERPROFILE%\Desktop`, `Documents` и др.) выполняет **worker в пользовательской сессии** (корректные права), служба лишь проксирует чанки через IPC.
- **Безопасность путей:** строгая валидация (аналог `safeJoin` Veyon) — запрет `..`, абсолютных/корневых путей и выход за пределы разрешённых папок (Desktop/Documents/lesson); канонизация и проверка префикса после normalize.
- **Целостность/лимиты:** чанки до 4 МиБ, суммарный лимит (напр. 2 ГБ/транзакция), **SHA-256** файла/пакета, проверка на приёмнике до фиксации; при несовпадении — `retry`.
- **Раздача `files.distribute {transfer_id, files[], dest_dir, conflict, open_after}`:** мастер выбирает файлы/папку → чанки → worker пишет в целевую папку (Desktop / папка урока), политика конфликта `OVERWRITE|RENAME|SKIP`, опц. `open_after` (ShellExecute).
- **Сбор `files.collect {transfer_id, pattern, recursive, exclude[], dest_folder}`:** маска (`*.py`, `*.html`), рекурсия, исключения (`*.lnk`, `~$*`); worker читает с `FILE_SHARE_READ | FILE_SHARE_WRITE` (открытые файлы), при ошибке — статус `locked` в отчёте с `retry`/`skip`.
- **Сортировка на мастере:** `<Папка_сбора>/<Дата_или_урок>/<ФИО_ученика_или_Hostname>/` (ФИО из `mod-classroom`, иначе hostname).
- **UI:** прогресс-бар, сводная таблица по каждому ПК (успешно / нет файлов / ошибка / locked).

### 8.13. Exhibit-режим (`demo`, расширение)

- Помимо `Master → Students`, добавить **`Student → Master(relay) → Other Students`**: мастер просит у выбранного ученика поток (`capture.start`, профиль `DEMO`), `master-core` **ретранслирует уже закодированные кадры без перекодирования** остальным через `demo.show`. Прямых соединений «ученик ↔ ученик» нет (модель доверия сохраняется; для 13 ПК нагрузка на ретрансляцию мала).
- На лету: `demo.switch_source {student_uid}`, `demo.pause`/`demo.resume`; при смене источника — переоткрытие подписки.

### 8.14. Регистрация учеников и «Поднять руку» (`classroom`, worker + service)

- **Регистрация:** `classroom.register_prompt {lock_input?}` → worker показывает поверх экрана окно «Введите ФИО» (Win32 topmost; при `lock_input` — с хуками `mod-input`); `classroom.register_submit {name}` → имя уходит в службу (кэш до logoff) и на мастер (сессия урока). Используется везде вместо hostname (`UPC01 → Иванов Иван`): подписи миниатюр, чат, очередь помощи, `exec`, папки сбора `mod-files`. Учитель может переименовать (`classroom.set_display_name`).
- **Поднять руку:** worker показывает в трее/компактной кнопке (или хоткее) «Позвать учителя» → `classroom.help_request {text?}`; мастер: бейдж/подсветка на миниатюре, список активных запросов с очередностью, звук, быстрые действия (чат / подключиться к экрану / сбросить `classroom.help_clear`).

### 8.15. Быстрый запуск и Co-Browse (`desktop`, worker)

- Всё в **пользовательской** сессии (не SYSTEM-терминал): `desktop.launch_app {path_or_preset, args}` (ShellExecute/`CreateProcessAsUser` с токеном пользователя; пресеты на мастере: VS Code, Python, браузер), `desktop.open_url {url}` (браузер по умолчанию), `desktop.presets` — список пресетов.
- **Co-Browse:** `desktop.cobrowse_apply {urls[], allow_only_domain?}` — перевести выбранных учеников на URL (открыть/переключить); опция «разрешить только этот домен» связывается с `mod-firewall` (`network.set_filter_mode` WHITELIST + `domain_allowlist={domain}` на время работы).

### 8.16. Схема рассадки и подгруппы (`master-core` + UI)

- **Room Layout:** 2D-расстановка миниатюр ПК, повторяющая кабинет (drag-and-drop, привязка к сетке, зум), сохраняется в конфиге мастера по `device_id`; влияет на порядок в сетке/демо.
- **Groups:** произвольные группы ПК («Вариант 1», «Вариант 2», «Ряд у окна»); любая команда (файлы, блокировка, правила сети, ссылка, демо, терминал) применяется к группе одним кликом (мастер разворачивает группу в список интерфейсов).

### 8.17. Активное окно и диспетчер окон/процессов (`windows`, worker + service)

- **Активное окно:** worker подписан на `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)` (или лёгкий polling 1–2 с) → `windows.foreground_changed {pid, exe_name, window_title, icon_hash}`. Иконки `.exe` кэшируются на мастере по `icon_hash`, запрашиваются один раз (`windows.get_icon {exe_path}` → PNG). На миниатюре — компактная иконка приложения + заголовок окна.
- **Закрытие:** `windows.list` (перечисление окон верхнего уровня/процессов сессии) → `windows.close {hwnd}` (мягко, `WM_CLOSE`) или `windows.kill {pid}` (жёстко, `TerminateProcess` через service/worker по согласованию прав).

### 8.18. Аннотации поверх экрана (`demo.annotate`, worker)

- Прозрачное click-through overlay-окно (`WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST`) в worker; рисование через Layered Window/GDI или Direct2D.
- Два сценария: (1) во время Демо (`Master→Students`) учитель рисует поверх трансляции; (2) **точечные подсказки** ученику — векторные штрихи поверх его экрана (`demo.annotate {strokes[], color, width, clear}`), мышь ученика не перехватывается.

### 8.19. Управление пользовательскими сессиями (`power`, расширение)

- `power.logoff {session_id?, force, delay_sec}` — `WTSLogoffSession` в службе (массовый выход); `power.lock_workstation` — `LockWorkStation` в worker.

### 8.20. Буфер обмена (`clipboard`, worker + service)

- **Синхронизация в `CONTROL`:** двусторонний обмен текстом и PNG (`clipboard.set`/`clipboard.changed`), лимит ~10 МБ, защита от зацикливания через `seq`/версию, тумблер вкл/выкл.
- **Блокировка (режим контрольной):** `clipboard.set_blocked {blocked}` → worker подписывается на `AddClipboardFormatListener` (`WM_CLIPBOARDUPDATE`) и при изменении очищает буфер (`EmptyClipboard`); опционально `mod-input` блокирует `Ctrl+C/Ctrl+V/Ctrl+Insert/Shift+Insert` в LL-хуке. Состояние в `state.json` (reconciliation).

---

## 9. Надёжность, наблюдаемость, нагрузка

- **Логи:** `tracing` → ротация в `ProgramData\TeaSup\logs\` (service/worker) и `%APPDATA%\TeaSup\logs\` (master); отдельный `audit.log` для привилегированных действий.
- **Переподключение:** QUIC 0-RTT/backoff; мастер переподключается при смене IP (discovery обновляет адрес).
- **Backpressure:** на каждый media-поток — ограниченная очередь (drop-oldest); control — отдельный поток.
- **13 ПК:** мониторинг ~2 fps на ПК — суммарно единицы Мбит/с; control/demo — до ~2–4 Мбит/с на активный поток. Ограничения CPU ученика: SW-энкод 480p@2fps дёшев; HW — для control.
- **Отказоустойчивость:** SCM recovery службы; watchdog воркера; reconciliation `state.json`; при перезапуске службы активные сессии переподключаются.

---

## 10. План разработки MVP (пошагово)

> MVP = связка service + worker + master с QUIC/TLS-аутентификацией, обнаружением, видеомониторингом, удалённым управлением и блокировкой ввода. Оценка — 6–9 недель на 1–2 разработчиков.

### Этап 0. Каркас и протокол (1.5–2 нед)
- Rust workspace, `rust-toolchain.toml`, CI (fmt/clippy/test, Windows runner), лицензия.
- `protocol` (proto + prost), `crypto` (Ed25519, rcgen, pinned rustls), `transport` (quinn, TLS 1.3), `ipc` (named pipe).
- `teasup-service`: установка/работа как Windows-служба (`windows-service`), конфиг, ключи.
- `teasup-worker`: запуск службой по сессии, IPC echo.
- `master` Tauri-оболочка + `master-core` (подключение по IP).
- **Критерий:** `teasup-cli ping` по QUIC с mutual-аутентификацией; IPC roundtrip; служба переживает перезапуск SCM.

### Этап 1. Discovery и каталог (1 нед)
- mDNS + UDP broadcast, `AgentRegistry` в master-core, pinning (TOFU + CLI-импорт ключей).
- **Критерий:** 13 агентов появляются в списке сами; чужой ключ отклоняется.

### Этап 2. Видеомониторинг (2–3 нед)
- `capture` (DXGI, мультимонитор) + `video` (H.264 SW, автодетект HW) в worker.
- QUIC uni-stream `media/<id>`, демультиплексор в master-core, WebCodecs-грид в UI.
- Режим `MONITOR`: 2 fps, downscale, адаптивный битрейт; восстановление после смены разрешения.
- **Критерий:** сетка 13 ПК в реальном времени; целевой CPU ученика на мониторинге — низкий (замерить); обрывы восстанавливаются.

### Этап 3. Удалённое управление (1.5–2 нед)
- Режим `CONTROL`: полноразмерный поток, окно управления на мастере.
- `input.inject` (SendInput) в worker; корректная раскладка/координаты.
- **Критерий:** учитель управляет мышью/клавиатурой ученика; масштабирование и несколько мониторов работают.

### Этап 4. Блокировка ввода + устойчивость (1–1.5 нед)
- `mod-input`: прозрачная блокировка (LL-хуки) и полная (overlay) + пропуск инъецированных событий.
- Reconciliation `input.locked`; авто-переустановка после рестарта воркера.
- **Критерий:** физический ввод заблокирован, экран видим; kill worker → блокировка восстанавливается; ограничения (secure desktop) задокументированы.

**Итог MVP:** ~6–9 недель; готовы service (Session 0) + worker (Session N) + master с QUIC/TLS и видеотрафиком.

### Post-MVP (модули по одному; P1 — критично для уроков, P2 — остальное)

**P1 — базовые педагогические модули (после MVP, в первую очередь):**
- **P1-5. Терминал + `exec` (SYSTEM)** — ConPTY-сессии от токена службы, xterm.js, таблица результатов по 13 ПК (см. §8.3).
- **P1-6. Контроль трафика + веб-фильтрация** — `mod-traffic` (ETW + DNS-прокси + socket→PID) и `mod-firewall`: панель «Трафик» (приложения, сайты/домены, байты, графики), мгновенные «в/из чёрного списка» (`network.block_domain` / `unblock_domain`), **режим «только белые списки»** (`network.set_filter_mode` BLACKLIST|WHITELIST) для сайтов и приложений (см. §8.5).
- **P1-7. `mod-files` (ТЗ п.1)** — раздача и сбор работ: потоки `files/<transfer_id>`, ФС в worker, `safeJoin`/SHA-256, конфликты имён, сортировка по ученикам/датам, обработка `locked`.
- **P1-8. `mod-classroom` (ТЗ п.3)** — регистрация ФИО (окно в worker) и «Поднять руку»: подписи вместо hostname, очередь запросов помощи.
- **P1-9. `mod-desktop` (ТЗ п.4)** — быстрый запуск приложений/ссылок в пользовательской сессии и Co-Browse (связка с `mod-firewall`).
- **P1-10. `mod-windows` (ТЗ п.6)** — активное окно/иконка на миниатюре, список окон/процессов, мягкое `WM_CLOSE` и `TerminateProcess`.
- **P1-11. Exhibit в `mod-demo` (ТЗ п.2) + аннотации (ТЗ п.7)** — `Student→Master(relay)→Students` без перекодирования, `switch_source`/`pause`; click-through overlay для рисования поверх демо и точечных подсказок ученику.
- **P1-12. `mod-clipboard` (ТЗ п.9)** — синхронизация текста/PNG в `CONTROL`, блокировка буфера (`AddClipboardFormatListener` + `EmptyClipboard`) в учебном режиме.
- **P1-13. Сессии и организация (ТЗ п.5,8)** — `power.logoff`/`power.lock_workstation`; Room Layout (2D-схема рассадки) и подгруппы ПК в UI мастера.

**P2 — остальное:**
- **Устройства** — USBSTOR watchdog 3 с, eject, микрофон/камера.
- **Чат**; **Демо `Master→Students`** (базовый сценарий); **Запись** (FFmpeg mux).
- **Упаковка/безопасность** (MSI/WiX, подпись, e2e, pen-test, документация).

> Идея на далёкое будущее (низкий приоритет): встроенные тесты/опросы учеников.

---

## 11. Риски и открытые вопросы

1. **Прозрачная блокировка** без драйверов не покрывает secure desktop/UAC — принять как ограничение.
2. **UDP/QUIC** в школьной сети: если фильтруется — предусмотреть TCP/TLS-фолбэк для control (не MVP).
3. **Воркер с SYSTEM-токеном** — компромисс ради защиты от завершения; альтернатива `run_as_user` снижает привилегии, но повышает риск обхода.
4. **HW-кодеки** — разная поддержка (NVIDIA/Intel/AMD) и FFmpeg-сборки; нужен надёжный SW-фолбэк и тесты.
5. **DoS/скорость** — 13 ПК: ограничения очередей, адаптация битрейта; отдельный контроль для demo.
6. **Антивирус/EDR** — служба SYSTEM + хуки/инъекции могут требовать white-listing; подпись бинарников.
7. **Лицензии** — FFmpeg (LGPL/GPL) и кодеки (H.264/OpenH264, AV1).
8. **Терминал на уровне SYSTEM** — максимальные права: доступ только `privileged`-мастерам, полный аудит, опционально подтверждение; при желании — режим read-only.
9. **Мониторинг трафика** — ETW/связка socket→PID не всегда надёжны для короткоживущих соединений; DNS-прокси видит только проходящий через него трафик; DoH/DoT/прямые IP обходят фильтр — документировать ограничения.
