# TeaSup · Отчёт для OpenCode по T10–T12

24 декабря 2026 г. Базовый коммит — ed602d2. До начала работы уже были локальные изменения Cargo.lock, transport, tasks/todo.md и новые каталоги capture, video, master-core, master и ui. Для воспроизведения нужен весь workspace из коммита с этим отчётом. Версия осталась 0.1.0.

## Результат

На Windows проверен путь от реального рабочего стола до двух одновременно видимых карточек WebView2. Два экземпляра агента на одном ПК слушали loopback на 11100 и 11101. Первый отдавал JPEG, второй H.264. Обе карточки показывали изображение 480×300. Снимки рабочего стола в репозиторий не записывались. После проверки Master, службы и воркеры завершены.

## Что изменилось

| Файлы | Поведение |
|---|---|
| crates/capture/src/lib.rs | DXGI удерживает кадр до CopyResource, затем вызывает ReleaseFrame даже при ошибке преобразования текстуры. Добавлен отдельный тест реального рабочего стола. |
| crates/video/src/lib.rs, ffmpeg.rs | Уменьшение BGRA с сохранением пропорций и округлением размеров до чётных. Отдельный FfmpegEncoder реализует Encoder. |
| crates/worker/src/lib.rs, monitor.rs, tests/worker.rs | Обработка capture.start, capture.stop, проверка параметров, отдельная блокирующая задача DXGI и кодирования, очередь IPC ёмкостью один кадр. При переполнении пропускается поступивший кадр. Команды читаются независимо от отправки. |
| crates/ipc/src/lib.rs | recv_output разрешает медиа до 4 МиБ с учётом обёртки. Для команд сохранён предел 256 КиБ. |
| crates/service/src/main.rs, lib.rs, monitor.rs | Опция --monitor для интерактивного процесса. Проверка Session ID через ProcessIdToSessionId. Запуск соседнего teasup-worker.exe, отдельный named pipe, случайные имя и токен, проверка hello и request_id, пересылка MediaFrame. Один активный просмотр на процесс. |
| crates/master-core/src/lib.rs, tests/master.rs | Monitor управляет отдельным QUIC-соединением, проверяет ID и размеры. Drop закрывает соединение. Добавлен тест полного пути с перезапуском. |
| crates/master/src/main.rs, tauri.conf.json | Включён глобальный Tauri API для существующего JS. Команды monitor и stop_monitor, до 13 tickets, отмена через oneshot, бинарный Channel. |
| ui/index.html, ui/main.js | Кнопки просмотра и остановки, статус и размеры, независимые canvas, освобождение ресурсов, защита от устаревших кадров. Данные агента вставляются через textContent. При обновлении списка просмотры останавливаются. |
| Cargo.lock, Cargo.toml службы и worker | Подключены локальные крейты, uuid и существующая версия windows с RemoteDesktop. FFmpeg остаётся внешним исполняемым файлом. |

## Контракт

Master отправляет capture.start с payload `preview|MONITOR|480|3`. Worker принимает ASCII ID до 64 символов из букв, цифр, дефиса и подчёркивания, ширину 64–960 и 1–5 кадров/с. Это верхняя граница. На статичном экране DXGI может не выдавать обновлений. Timeout повторяет чтение, ACCESS_LOST приводит к повторной инициализации.

Worker выдаёт IpcFrame.media с stream_id, pts_us, шириной, высотой и keyframe. Служба использует существующий send_media_once, то есть отдельный однонаправленный поток QUIC на кадр и логический ID внутри MediaFrame. Схемы Protobuf сохранены. Остановка из UI закрывает выделенное соединение, служба снимает задачу и завершает дочерний процесс через kill_on_drop. Ping использует своё соединение.

В Tauri передаются 8 байт pts_us (i64 little endian) и данные кадра. JPEG определяется по FF D8 и декодируется createImageBitmap. Для H.264 используется Annex B, параметры avc1 берутся из SPS, кадр декодируется VideoDecoder и выводится в canvas. Все текущие пакеты независимы. Для перехода на GOP с зависимыми кадрами потребуется упорядочивание, передача типа кадра и восстановление с IDR.

## Локальный запуск

Выполнить из корня проекта в интерактивном PowerShell. Дождаться запуска службы перед открытием Master. Для теста на одном компьютере используется один локальный каталог идентичностей.

```powershell
cargo build --workspace --locked
.\target\debug\teasup-service.exe --monitor --listen 127.0.0.1:11100 --keys-dir target/preview-test
```

Во втором окне из того же каталога запустить Master.

```powershell
$env:TEASUP_MASTER_KEYS = (Resolve-Path target/preview-test).Path
.\target\debug\teasup-master.exe
```

Нажать Add agent с адресом 127.0.0.1 и портом 11100, затем «Просмотр». Для второй карточки использовать другой ID, имя и порт 11101. Во время проверки отдельная копия FFmpeg была установлена только в игнорируемый target. Если каталог очищен, его можно восстановить первой командой ниже. В отдельном окне запустить второй экземпляр службы.

```powershell
python -m pip install --only-binary=:all: --no-deps --target target/ffmpeg-test imageio-ffmpeg==0.8.2
$env:TEASUP_FFMPEG = (Resolve-Path 'target/ffmpeg-test/imageio_ffmpeg/binaries/*.exe').Path
.\target\debug\teasup-service.exe --monitor --listen 127.0.0.1:11101 --keys-dir target/preview-test
```

## Проверки

Для JPEG использовать окно без TEASUP_FFMPEG и TEASUP_TEST_AVC. Интерактивные тесты помечены ignore, запускаются явно. Перед desktop_monitor_roundtrip собрать бинарники в стандартный target/debug.

```powershell
cargo test -p teasup-capture desktop_dxgi -- --ignored --nocapture
cargo test -p teasup-master-core desktop_monitor_roundtrip -- --ignored --nocapture
$env:TEASUP_FFMPEG = (Resolve-Path 'target/ffmpeg-test/imageio_ffmpeg/binaries/*.exe').Path
cargo test -p teasup-video ffmpeg_probe -- --ignored --nocapture
$env:TEASUP_TEST_AVC = '1'
cargo test -p teasup-master-core desktop_monitor_roundtrip -- --ignored --nocapture
```

- DXGI получил 1440×900, 5 184 000 байт BGRA. Размеры совпали, изображение содержало ненулевые цветовые данные.
- JPEG прошёл через worker, IPC, службу, QUIC и MasterCore. Один проверенный пакет составил 15 371 байт. H.264 по тому же пути дал 56 276 байт. В обоих запусках второй одновременный запрос к тому же агенту отклонён, повторное подключение после остановки успешно.
- FFmpeg из TouchDesigner с QSV не смог закодировать пробный кадр. В отдельной сборке imageio-ffmpeg выбран libx264, тестовый пакет 702 байта содержал SPS, PPS и IDR. В WebView2 визуально проверены обе карточки.
- При повторной проверке первый кадр однажды оказался чёрным. Захват теперь пропускает события с LastPresentTime == 0, а тест ждёт ненулевого изображения до 5 секунд. Точная причина чёрного кадра не установлена. После изменения повторно прошли desktop_dxgi и сквозной JPEG. WebView2 и H.264 проверялись до этой последней правки.
- Прошли cargo build --workspace --locked, cargo test --workspace --locked, cargo fmt --all -- --check, cargo clippy --workspace --all-targets --locked -- -D warnings и node --check ui/main.js. Graphify update обновил graph.json и GRAPH_REPORT.md, 654 узла и 1155 связей. Правила исключений убрали из графа ранее учтённые сторонние файлы.

## Ограничения и продолжение

1. Режим --monitor работает при запуске службы как консольного процесса в пользовательской сессии. Session 0 исключена. Для SCM ещё нужен запуск worker через диспетчер WTS, с проверкой ACL и PID. Текущий pipe использует существующую DACL. Для стенда с несколькими ПК требуется отдельная настройка доверия к каждому агенту. Не переносить приватные seed между ПК.
2. По умолчанию используется JPEG. Для H.264 путь задаётся локально абсолютным TEASUP_FFMPEG. Порядок проб NVENC, QSV, AMF, libx264, libopenh264. Выбор сохраняется на просмотр. При отказе выбирается JPEG. Работа аппаратных кодировщиков не подтверждена.
3. Реализация FFmpeg CLI запускает процесс на каждый независимый кадр. Для CONTROL и высокой частоты потребуется долговременный энкодер. Бюджет CPU, фактический FPS и нагрузка 13 машин не измерялись.
4. Проверялся первый выход первого адаптера. Смена разрешения, secure desktop, несколько мониторов и длительное восстановление после потери устройства требуют отдельного стенда.
5. Существующий discovery в master-core подставляет loopback. Для проверки других ПК потребуется корректный адрес. Полную приёмку Phase 3 на 13 ПК пока оставлять открытой.
