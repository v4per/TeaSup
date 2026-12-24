# Capability Map: TeaSup (Next-Gen Veyon)

> Источник: `TeaSup_Architecture.md`, `DEVELOPMENT_PLAN.md`, ТЗ.
> Модель идентификаторов стабильна; спецификации/планы ссылаются на эти id. Зависимости направлены от нижних к верхним (без циклов).

| Module id | Ответственность | Зависит от | Процесс |
|---|---|---|---|
| `core` | Workspace, `common`, `crypto`, `protocol`, `transport`, `ipc` | — | библиотеки |
| `service` | Windows-служба (Session 0, SYSTEM): QUIC-сервер, auth/authz, роутер, менеджер сессий, discovery, reconcile, watchdog | `core` | Session 0 |
| `worker` | Хост сессионных модулей (Session N): IPC-клиент, `ModuleManager`, allow-list | `core`, `service` (IPC) | Session N |
| `master` | `master-core` (сеть, модель, потоки, запись) + Tauri 2 UI | `core` | пользователь |
| `cli` | `teasup-cli`: ключи, trust, ping, конфиг | `core` | пользователь |
| `discovery` | mDNS + UDP broadcast (`_teasup._udp.local`, UDP 11300) | `core` | service + master |
| `capture-video` | DXGI Desktop Duplication + кодеки (FFmpeg H.264/VP8/VP9/AV1, HW/SW), профили MONITOR/CONTROL/DEMO | `core` | worker + master |
| `input-lock` | Прозрачная/полная блокировка ввода (LL-хуки/overlay), инъекция ввода | `core` | worker |
| `terminal` | ConPTY-сессии **на уровне SYSTEM**, массовый `exec` | `core` | service |
| `usb` | USBSTOR watchdog (3 с), eject (SetupAPI), медиа-устройства | `core` | service |
| `net-control` | Firewall API, чёрные/белые списки (включая режим WHITELIST), DNS-прокси, мониторинг трафика (ETW+socket→PID) | `core` | service |
| `power-session` | Питание, `logoff`, `lock_workstation` | `core` | service (+worker) |
| `files-work` | Раздача/сбор работ: `files/<transfer_id>`, ФС в worker, `safeJoin`/SHA-256 | `core` | service + worker |
| `classroom` | Регистрация ФИО, «Поднять руку» | `core` | worker (+service) |
| `desktop-launch` | Запуск приложений/URL в сессии пользователя, Co-Browse | `core` | worker |
| `windows-manager` | Активное окно/иконка, список, `WM_CLOSE`/`TerminateProcess` | `core` | worker (+service) |
| `clipboard` | Синхронизация текста/PNG, блокировка буфера | `core` | worker (+service) |
| `demo-exhibit` | Демо `Master→Students`, Exhibit `Student→Master(relay)→Students`, аннотации | `core`, `capture-video` | worker + master-core |
| `chat` | Адресные/широковещательные сообщения | `core` | worker + service |
| `recorder` | Запись потока в MP4/MKV (FFmpeg) на мастере | `core`, `capture-video` | master-core |
| `layout-groups` | 2D-схема рассадки и подгруппы ПК | `master` | master-core + UI |
| `configurator` | Каталог ПК, подключение по IP или имени без порта, MAC и Wake-on-LAN | `master`, `discovery` (интеграция) | master-core + отдельное окно Tauri |

## Build order (MVP → Post-MVP)

1. `core` → `service` + `worker` + `master` (skeleton, handshake) → `discovery`.
   - После каркаса Master и discovery: `configurator` (T9a–T9b). Пробуждение на стороне Master не зависит от `power-session`.
2. `capture-video` (monitor) → `input-lock` (control + блокировка) — **MVP**.
3. Post-MVP P1: `terminal`, `net-control`, `files-work`, `classroom`, `desktop-launch`, `windows-manager`, `demo-exhibit` (Exhibit + аннотации), `clipboard`, `power-session`, `layout-groups`.
4. Post-MVP P2: `usb`, `chat`, базовый `Master→Students` demo, `recorder`, упаковка/безопасность.
