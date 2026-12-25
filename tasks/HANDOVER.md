# TeaSup — передача работы другому агенту (handover)

## T19 — начальная модель classroom

Пользователь перенёс все испытания на VM ближе к завершению разработки. T18 по-прежнему не проверен через SCM/WTS под SYSTEM; ограничения ниже остаются актуальными.

Добавлены `classroom.proto` с типами имени, запроса помощи и состояния и локальная модель `crates/worker/src/classroom.rs`. В одном IPC-соединении worker принимает `register_submit`, `set_display_name`, `help_request`, `help_clear`, `status`; валидирует UTF-8/ограничения длины и управляющие символы, отдаёт типизированное состояние. Состояние живёт только до закрытия конкретного IPC-соединения, а не до logoff. `register_prompt` и другие нереализованные действия возвращают ошибку. Исправлен прежний ложный успех для произвольных classroom-команд вне сессии.

Это только внутренний прототип: запросов ученика и окна регистрации нет, служба и мастер не маршрутизируют classroom, интерфейс учителя/бейдж/очередь/звук отсутствуют, хранение до logoff и привязка к ID сессии не реализованы. Не считать T19 завершённой и не раскрывать неаутентифицированную точку записи состояния. Следующий шаг — спроектировать жизненный цикл пользовательского процесса и состояние по WTS-сессии, затем реализовать пользовательское окно и аутентифицированный канал событий к службе/мастеру; проверить смену пользователя, logoff и несколько одновременных сессий.

## Актуально: T18, аварийная публикация и проверка UI

**Попытка стендовой проверки после `c61b27f`.** Доступная вне песочницы машина определилась как физический компьютер Intel; токен текущего пользователя не повышен (группа Administrators — deny-only). Команда Hyper-V `Get-VM`, работающие процессы VM-консолей и служба `TeaSupService` не обнаружены. Это не доказывает отсутствия стенда в сети, но доступ к изолированной VM с административными правами и интерактивной пользовательской сессией в текущем окружении не предоставлен. Поэтому SCM/WTS, SID и ACL helper не проверялись и проблемы стенда не исправлялись. Не устанавливать службу на этот физический компьютер в качестве замены: она слушает все интерфейсы и может затронуть сетевое восстановление T16. Нужен доступ к изолированному Windows-стенду согласно `tasks/T18_WINDOWS_STAND.md`.

Подготовительная сборка `cargo build --workspace --all-features` прошла на HEAD `c61b27f53983a77a62d7aa90e6f4d49fe92af767`. SHA-256 локальных debug-бинарников: `teasup-service.exe` — `81a250a467cefef435451280064e16e31bd5aaecb9c3027011274ea0842947bc`; `teasup-worker.exe` — `2b2c335d82f9ea820294af85037c605383f87f050508985cbc15e13ab9afb47e`. Сборка не подтверждает запуск SYSTEM.

Рабочее дерево содержит незакоммиченные изменения T18 предыдущей работы и этой итерации. Не терять их и не считать старые разделы ниже актуальным статусом: путь QUIC → IPC → пользовательский файловый helper и UI уже подключены, но SCM/WTS под SYSTEM ещё не проверены. Перед работой заново проверить `git status` и HEAD.

`crates/worker/src/files.rs`: временный файл создаётся с `FILE_FLAG_DELETE_ON_CLOSE`, поэтому удаление назначено одновременно с созданием. После проверки размера и SHA-256 и `sync_all` создаётся hard link с целевым именем, без замены существующего; дескриптор исходного временного имени остаётся открытым до завершения и при закрытии Windows удаляет именно временное имя. Таким образом, при гибели процесса до ссылки удаляется временный файл, после ссылки остаётся полный результат. Старое снятие флага удаления и переименование больше не применяются. Родительские каталоги остаются заблокированы от переименования, reparse points отклоняются. На файловой системе без hard links публикация завершается ошибкой, небезопасного fallback нет. Поведение при отключении питания/сбое файловой системы и иных файловых системах не доказано; долговечность `sync_all`/метаданных ссылки отдельно исследовать. Предыдущие записи об оставшемся окне в этом механизме — история.

На обычном Windows-токене прошли тесты с принудительной гибелью дочернего процесса до и после создания ссылки, cleanup, запрет перезаписи, проверка SHA-256 и цепочка loopback QUIC → relay → IPC → helper в тестовом процессе. Выполнены `cargo fmt --all`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features`, `node --check ui/main.js` и `graphify update .`; ignored-тесты не запускались. В браузере с моками Tauri проверены открытие диалога, валидация пустого пути, сообщения ошибки и успеха; исправлено горизонтальное переполнение поля. Это не проверка настоящего WebView2 и не передача между компьютерами.

Следующее обязательное действие — выполнить [план Windows-стенда T18](T18_WINDOWS_STAND.md): настоящий SCM → WTS → отдельный helper, SID пользователя и ID сессии, ACL/PID/secret pipe, Documents и hard links, отказные и аварийные сценарии, авторизация и регрессия capture/input. Стенд не проводился: доступной изолированной VM с администратором и настроенным мастером нет. Без результатов не объявлять T18 готовой к развёртыванию. T16 остаётся закрытым для удалённого изменения.

> **Исторический срез 0.4.0:** сведения о Git и T18 ниже могли устареть; приоритет у раздела «Актуально: T18» выше и текущего состояния репозитория.
> Читать в первую очередь: `AGENTS.md`, этот срез, `tasks/T16_WINDOWS_STAND.md`, `spec/SPEC-teasup-v1.md`, `TeaSup_Architecture.md`, `tasks/todo.md` и `tasks/OPENCODE_MEDIA_REPORT.md`.

## Текущая передача следующему агенту — 0.4.0

**Контекст.** TeaSup — Windows 10/11 x64, класс из 13 ПК, Rust-служба и мастер Tauri/WebView2, без kernel-драйверов. Рабочая ветка `main`, репозиторий `https://github.com/v4per/TeaSup`. Перед изменениями проверить `git status`, последние коммиты и наличие параллельной работы; сохранить чужие изменения. Соблюдать `AGENTS.md`: сначала Graphify для кодового поиска, профильные skills, после правок кода — Graphify, fmt, clippy и тесты.

**Что сделано.** Работают основы QUIC/TLS и протокола, каталог компьютеров и ввод IP/имени без порта, MAC для Wake-on-LAN, медиа JPEG/H.264 и локальный просмотр, ввод, блокировка, терминал и переподключение. Проверки отдельных частей проводились локально; подтверждения работы всего класса из 13 ПК, WoL в LAN и некоторых сценариев DXGI/SCM нет. Детали и оговорки — в `README.md`, `tasks/todo.md` и `tasks/OPENCODE_MEDIA_REPORT.md`.

**T16 — подготовка, не готовая к эксплуатации.** В `crates/service/src/network.rs` и `network.proto` есть протокол и внутренняя реализация политик firewall, DNS-прокси и повторного применения. Все изменяющие удалённые `network.*` команды намеренно отклоняются в `dispatch`, включая запросы privileged-мастера; не снимать ограничение до проверки и устранения недостатков. Master/CLI/UI для управления сетью не интегрированы. `network.json` — отдельное состояние от `state.json` блокировки ввода. При изменении политики сначала восстанавливается исходное состояние, затем создаётся новый журнал; переход не атомарен, на время между политиками защита снимается.

**Восстановление.** `network_recovery.rs` сохраняет конфигурацию DNS активных адаптеров, исходные профили firewall и имена правил, использует DPAPI и счётчик поколений. `secure_recovery_dir.rs` защищает каталог `%SystemRoot%\System32\TeaSupNetworkRecovery`; граница доверия включает SYSTEM и администраторов. `run_scm` восстанавливает ожидающий журнал до готовности службы. Общее эксклюзивное владение ограничивает одновременную работу службы и стендового процесса. DPAPI работает в контексте учётной записи, поэтому журнал службы должен создаваться и восстанавливаться от LocalSystem; администратор под своей учётной записью не эквивалентен SYSTEM. Режимы DHCP/static предусмотрены в модели и тестах, но восстановление реальных настроек Windows ещё не доказано.

**Стенд.** Подготовлен необязательный бинарник `teasup-network-stand` (feature `network-stand`), запускаемый только с подтверждающим аргументом и от LocalSystem. Он применяет две фиксированные политики и отключает их, сравнивает активные DNS и firewall с исходным состоянием и проверяет отсутствие созданных правил. Ограничения, команды, регистрация задания и меры восстановления описаны в `tasks/T16_WINDOWS_STAND.md`. Наличие VM, снимка и консоли бинарник сам не проверяет. Использовать только изолированную VM со снимком и доступом к консоли гипервизора; никогда не выполнять испытания на рабочем компьютере класса. Доступный ранее сеанс не имел администраторского токена, стенд и запущенная служба не были доступны: реальный прогон не проводился.

**Проверки перед публикацией.** Для `cdf9502` прошли `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features`, `graphify update .`. Тесты DPAPI и локальных сокетов выполнялись вне ограниченной песочницы. Игнорируемые тесты, требующие SYSTEM, интерактивного рабочего стола или FFmpeg, не подтверждены этим прогоном. Проверен отказ стендового бинарника без аргумента и при запуске обычным пользователем; реальный DNS/firewall и SCM этими проверками не затрагивались.

**Риски для следующей работы.**

- Сверить и испытать аварийные окна записи: `begin()` резервирует поколение до записи журнала; `restore_guarded()` отмечает поколение завершённым до удаления журнала. Сбой в промежутках может привести к отказу запуска SCM из-за несогласованного маркера/журнала. Не удалять или сбрасывать их вручную без изучения последствий; разработать и проверить безопасную процедуру восстановления.
- Проверить частичный отказ восстановления, исчезновение или появление адаптера, изменение настроек извне, DHCP/static, IPv6/VPN, политики домена, конфликт имён правил, сохранение чужих правил, ACL/reparse и запуск/остановку SCM. Модельный тест не доказывает корректность Windows API. Стендовый бинарник не внедряет управляемые точки отказа и не проверяет все эти случаи.
- IPv6-DNS, DoH/DoT и жёстко заданные DNS могут обходить фильтрацию; состав активных адаптеров может измениться после снимка. Firewall block перекрывает allow; обязательно проверить связь с мастером и реальные ограничения выбранной политики.
- В существующем T15 терминал описан как выполняющийся в службе SYSTEM, тогда как `AGENTS.md` требует опасные операции в отдельном helper-процессе пользовательской сессии. Это архитектурное расхождение требует отдельного анализа и исправления; не считать текущий терминал соответствующим этому требованию.
- В старых разделах ниже встречаются утверждения о незакоммиченном T16, ошибках компиляции, сбросе DNS в DHCP и автоприменении после запуска. Это исторические записи и не отражают текущее состояние.

**Рекомендуемый порядок.**

1. Получить доступ к отдельной Windows VM, проверить снимок, консоль и токен; сохранить DNS, firewall, версии и конфигурацию как в стендовой инструкции.
2. Проверить SCM/ACL и штатный запуск локального стендового бинарника, затем каждый аварийный сценарий с доказуемым сравнением до/после; фиксировать результаты и ошибки. Не открывать удалённые команды ради теста.
3. Исправить обнаруженные дефекты и аварийные окна, добавить значимые тесты, повторить стендовые сценарии и обновить отчёт. При неустранимой ошибке оставить fail-closed и описать процедуру оператора.
4. После успешной проверки реализовать интеграцию T16 в master-core, Tauri, CLI и UI, согласовать безопасность и критерии приёмки и только затем рассмотреть включение удалённых команд.
5. Продолжить по `tasks/todo.md`: T17 traffic, T18 files, T19 classroom, T20 desktop, T21 windows, T22 demo, T23 clipboard, T24 power, T25 layout; затем P2. Проверять актуальность задач по коду и согласовывать приоритет с пользователем.

## T18: начальная проверка файлового потока

**Актуальное продолжение T18 (рабочее дерево, не закоммичено):** удалённая команда `files.distribute` подключена для privileged-мастера. Служба выбирает активную сессию, запускает helper через `WTSQueryUserToken`, ограничивает передачу одним одновременным файлом и 256 МиБ, проверяет поток и ведёт аудит; helper записывает файл в Documents пользователя без перезаписи существующего. Master-core посылает файл по QUIC с подтверждением каждого кадра; в карточке ПК добавлено окно отправки по полному локальному пути. Реализована только отправка одного файла; сбор, вложенные пути, выбор конфликтов, прогресс и массовая передача не реализованы. Предыдущие записи об отключённой команде сохранены ниже как история.

Временный файл получает delete-pending по открытому дескриптору: тест принудительно завершает дочерний процесс и подтверждает удаление файла. До публикации флаг снимается, затем выполняется переименование: авария между снятием и переименованием, а также между созданием и установкой флага может оставить временный файл. Полная очистка во всех аварийных точках не доказана; не удалять чужие файлы автоматически без надёжной идентификации. В локальном сквозном тесте обнаружено ошибочное имя результата из-за отсутствовавшего завершающего UTF-16 нуля в буфере Windows API; буфер исправлен, восемь повторов прошли.

Проверены `cargo test --workspace --all-features`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo fmt --all`, `node --check ui/main.js`, `graphify update .`, отправитель по loopback QUIC, отказ непривилегированному мастеру, локальная цепочка QUIC → relay → IPC → helper с обычным пользовательским токеном и принудительное завершение дочернего процесса. Тест цепочки запускает helper внутри тестового процесса: реальный путь SCM → WTS → отдельный helper **не проверен**, UI кликами не проверен. Доступный сеанс не имеет административного токена и служба не обнаружена даже вне песочницы. Для стендовой проверки нужны отдельная VM, снимок, консоль и активная пользовательская сессия; проверить токен/SID helper, ACL pipe, Documents/OneDrive reparse, все аварийные точки, авторизацию, занятость, отключение сети/пользователя и прежний capture worker (общий код запуска изменён). До этих проверок не развёртывать на рабочих ПК. Ограничение команды сети T16 по-прежнему действует.

**Продолжение: пользовательский helper и прокладка (изменения не закоммичены).** `session::UserWorkerToken` получает primary token активной сессии через `WTSQueryUserToken`, проверяет ID сессии и отклоняет системные SID. `start_user_helper` создаёт named pipe с ACL для SID того же токена, запускает worker с `--file-helper` и проверяет PID, ID сессии и одноразовый секрет. Запуск дочернего процесса ограничивает наследуемые handles списком и создаёт user environment; это также затрагивает общий код запуска старого worker, поэтому обязательно проверить прежние capture/input через SCM. В `worker::files::serve` helper выбирает Documents текущего пользователя через Windows Known Folder и по IPC принимает один файл (ограничение 256 МиБ), подтверждая каждый кадр. Примитив `service::files::relay` проверяет поток и последовательность подтверждений и передаёт кадры в helper; он пока не зарегистрирован как удалённый маршрут. Локальные тесты используют обычного пользователя и временный каталог, не проверяют WTS или SCM.

**Остаётся обязательно:** реальный запуск helper из службы SYSTEM и проверка его токена/ACL/окружения на изолированном Windows-стенде с активной пользовательской сессией; отсутствие залогиненного пользователя; совместимость существующего worker; безопасность каталога и reparse; завершение/обрывы и уборка временных файлов (при принудительном `TerminateProcess` `Drop` не запускается). Пока нет удалённой авторизации/маршрута, ограничения параллельности, подключения master-core и UI, реального end-to-end через службу и сбора файлов. Не открывать файловые операции удалённо до проверки этих пунктов. Отдельно спроектировать аварийную очистку временных файлов и безопасное поведение при отключении пользователя.

Проверено: `cargo fmt --all`, `cargo test --workspace --all-features`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `graphify update .`; отдельно тесты локального IPC helper и прокладки, включая отказ при неверном хэше. Общий прогон выполнен до последнего добавленного теста отказа, который затем прошёл отдельно. SYSTEM/SCM и полноценный удалённый сценарий не проверены.

**Продолжение T18 (рабочее дерево, поверх `487577b`).** Добавлен экспериментальный `crates/worker/src/files.rs`: локальный `Receiver` принимает только один файл с одним компонентом имени и заранее доверенный существующий локальный root; открывает предков без share-delete, отклоняет reparse points, создаёт временный файл, проверяет поток и публикует без перезаписи через `SetFileInformationByHandle`. При отмене/ошибке старается удалить временный файл по дескриптору. Процесс под LocalSystem/LocalService/NetworkService отклоняется. Тесты во временном пользовательском каталоге проверяют успешную запись, отказ при существующем файле и неверном хэше, отмену и удержание каталога. Это не готовый безопасный `safeJoin` для всех условий: разрешённые корни, гонки и reparse на реальном стенде, cleanup после аварии, квоты и nested paths ещё не решены.

**Архитектурный блокер:** при SCM `session::spawn_in_session` копирует токен `winlogon`, поэтому worker в пользовательской сессии фактически работает от SYSTEM. Это не пользовательский токен и не соответствует `AGENTS.md`. Не подключать файловую запись к нему. Требуется отдельный helper, запускаемый с проверенным токеном активного пользователя (включая отсутствие вошедшего пользователя, lifecycle, профиль и границы доступа), проверить его токен и IPC ACL на Windows-стенде. Локальная проверка системных SID является дополнительной защитой, а не заменой корректного запуска и проверки среды.

В `ipc.proto` добавлен вариант `FileFrame`, в `teasup-ipc` — ограниченный `recv_file`; в `teasup-transport::file_transfer` — ограниченные отправка/приём кадров. Проверены отдельные IPC round-trip и обмен кадром по loopback QUIC с проверкой сертификатов. **Файловый маршрут master → QUIC → service → IPC → worker не подключён**, авторизация/аудит, управление потоком, отказоустойчивость, корни и общие лимиты не интегрированы; UI и операции раздачи/сбора не реализованы. Файловые команды по-прежнему не доступны удалённо. Следующий шаг — сначала безопасный пользовательский helper и проверка прав, затем сквозное подключение и тесты, после этого UI. Не представлять эти заготовки как готовую передачу файлов.

Выполнены `cargo fmt --all`, `cargo test --workspace --all-features`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `graphify update .`. Часть Windows/DPAPI/IPC тестов и файловые тесты запускались вне песочницы под обычным пользователем; SYSTEM, реальные права пользователя в интерактивной сессии, reparse-атаки и полноценный UI не проверялись. Политики `OVERWRITE`/`RENAME`, сбор, многофайловые квоты и cleanup оставшихся после аварии временных файлов не реализованы. Удалённые команды намеренно остаются закрыты.

После `487577b` начат T18: `crates/protocol/src/file_transfer.rs` проверяет относительный Windows-путь на уровне текста, идентификатор, ограничение файла, последовательные смещения, размер чанка до 4 МиБ и SHA-256. Ошибка чанка блокирует завершение проверки. Пустые файлы поддерживаются. `worker::dispatch` для файловых команд теперь возвращает ошибку, а не ложный ответ об успехе. Есть тесты корректного потока, недопустимых путей, пустого файла, превышения лимита, смещения и хэша. Выполнены `cargo fmt --all`, `cargo test --workspace --all-features`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `graphify update .`.

Это только начало, без файлового ввода/вывода и подключения к QUIC/IPC. Проверка строк не является `safeJoin` и не защищает от reparse points, подмены каталогов и гонок. Следующий шаг — спроектировать разрешённые корни и безопасную работу по дескрипторам в пользовательском worker, временные файлы и атомарную публикацию после проверки, общие квоты, отмену и очистку, затем IPC/QUIC, авторизацию, аудит, политики конфликтов, сбор и UI. Нельзя считать передачу файлов работающей или открывать её для удалённых вызовов до завершения этих проверок. Три коммита T17 находятся локально поверх опубликованного `cdf9502`; они не были отправлены на GitHub в этой работе.

## T17 traffic — служба и интеграция готовы (поверх 0.4.0, локально)

**Сделано.** `crates/protocol/proto/teasup/v1/traffic.proto` (`TrafficWatch`, `TrafficApp`, `TrafficSite`, `TrafficReport`, `TrafficHistory`), экспорт в `crates/protocol/src/lib.rs`. `crates/service/src/traffic.rs`: команды `traffic.watch/snapshot/clear/history` (только privileged, audit), фоновая выборка по uni-stream событиями `traffic.summary`, кольцо истории (до 240 отчётов, обрезка по `CONTROL_MAX`), агрегация `Aggregator` (приложения по пути процесса, сайты по IP+домену, top-N, накопление за сеанс, дельты из ESTATS). Сбор: `GetExtendedTcpTable` (IPv4/IPv6 TCP) + `GetExtendedUdpTable` (IPv4/IPv6 UDP, только приложения), ESTATS `DataBytesIn/Out` для ESTABLISHED IPv4 TCP (`SetPerTcpConnectionEStats`/`GetPerTcpConnectionEStats`), пути процессов через `OpenProcess`+`QueryFullProcessImageNameW`, домены — из DNS-прокси `network.rs` (`a_records` пишет IP→qname в `traffic::record_domain`). Ветка `module::TRAFFIC` в `serve_connection`, тесты `traffic::tests::*`, `traffic_requires_privileged_master`, `traffic_snapshot_returns_report_for_privileged_master`.

**Ограничения (не проверено на VM/стенде).** IPv6 TCP попадает в счётчики подключений/приложений без байт; UDP-потоки без удалённого адреса и байт (нужен ETW `Microsoft-Windows-Kernel-Network`); событие `traffic.flow` не эмитится — потоки свёрнуты в `traffic.summary`; домены известны только когда работает DNS-прокси T16 (до снятия fail-closed gate — только IP; DoH/DoT и прямой IP мимо); несколько доменов на одном IP перезаписывают друг друга. Не проверено вживую: ESTATS под SYSTEM, `GetExtendedTcpTable` на живом трафике, реальные домены через прокси.

**Интеграция (локально).** `master-core`: `traffic_snapshot(conn, top_n)`, `traffic_clear`, `traffic_history`, `network_domain(conn, action, domain)`; `traffic.snapshot` теперь принимает опциональный `TrafficWatch` (`top_n`). Tauri: `traffic_snapshot(ids, topN)`, `traffic_clear(ids)` (параллельно по 13 ПК, тайм-ауты 10/15 с, ошибки по ПК), `network_domain(id, action, domain)`. CLI: `traffic <addr> --keys-dir <dir> [--top N] [--clear] [--history]`. UI: кнопка «Трафик» и `<dialog id="traffic">` — выбор ПК, автообновление 2 с, таблицы приложений и сайтов с байтами, кнопка «Заблокировать/Разблокировать» домен (вызывает `network.block_domain/unblock_domain`, пока T16 gate закрыт — вернёт ошибку). Проверено: fmt/clippy/tests, `node --check ui/main.js`, CLI `traffic --top 3` на loopback-службе (реальные процессы и внешние IP, байты 0 без SYSTEM/ESTATS).

**Не сделано.** Панель «Трафик» не проверялась кликами в Tauri-окне; `traffic.watch` (стрим `traffic.summary`) в master-core/Tauri не подключён — UI опрашивает `traffic.snapshot` каждые 2 с; графики истории не рисуются (`traffic.history` доступен в CLI); проверка на 13 ПК/стенде впереди.

---

## 0.1. Исторический срез T16 до версии 0.4.0 (устарел)

**Git.** HEAD `07c529f` поверх `26307ea` (T15 и восстановление сессии закоммичены и проверены). T16 не закоммичен; дерево грязное:
- изменены: `crates/protocol/build.rs` (добавлен `network.proto`), `crates/protocol/src/lib.rs` (экспорт `Network*`), `crates/service/Cargo.toml` (features Win32: WindowsFirewall/Com/IpHelper/Ndis/WinSock), `crates/service/src/lib.rs` (`mod network;` + ветка `module::NETWORK` в `serve_connection`);
- новые: `crates/protocol/proto/teasup/v1/network.proto` (сообщения `NetworkBlockInternet/FilterMode/DomainFilter/Domain/App/AppRules/Status`; поле `NetworkStatus.master_ip`), `crates/service/src/network.rs`.

**Что уже реализовано в `network.rs` (дизайн):**
- Все команды `network.*`: `block_internet`, `set_filter_mode`, `set_domain_filter`, `block_domain/unblock_domain`, `block_app/unblock_app`, `set_app_rules`, `status`. Только privileged-мастера (`host.auth.is_privileged`), всё пишется в `audit.log`.
- Чистая (тестируемая без Win32) логика: `Mode` (BLACKLIST/WHITELIST), `Policy` (load/save JSON), нормализация доменов/приложений, `DnsShared::permits` (suffix-match по `.`), `plan_rules` (`RuleSpec`), `dns_block_remote` (диапазоны для блокировки прямого DNS), разбор DNS-запроса (`qname`) и ответы NXDOMAIN/SERVFAIL.
- DNS-прокси `127.0.0.1:53` (UDP+TCP, tokio): WHITELIST резолвит только `domains` (иначе NXDOMAIN); BLACKLIST — NXDOMAIN для `domains`, прочее форвардит. Upstream — из активных адаптеров (`GetAdaptersAddresses` → `FirstDnsServerAddress`), сохраняется в `Policy.upstream` (переживает рестарт).
- Firewall через COM: `INetFwPolicy2` CLSID `{E2B3C97F-6AE1-41AC-817A-F6F92166D7DD}`, `INetFwRule` CLSID `{2C5BC43E-3369-4C33-AB0C-BE9469677AF4}`. Default-deny по профилям DOMAIN/PRIVATE/PUBLIC (`put_DefaultOutboundAction`), правила-группы `TeaSup-Allow`/`TeaSup-Block`, удаление старых по сохранённым именам (`Policy.rules`), добавление `INetFwRules::Add`. Allow: inbound UDP 11100/11300 от LocalSubnet, loopback, LAN 11100/11300, сам exe службы, IP мастера, app-allowlist (WHITELIST). Block: app-list (BLACKLIST) и «DNS 53/853» для всех, КРОМЕ loopback и upstream (block-правила перекрывают allow, поэтому широкий port-block не годится — используется дополнение диапазонов адресов).
- DNS-адаптеры: `SetInterfaceDnsSettings` (Version=1, `DNS_SETTING_NAMESERVER`) на 127.0.0.1 при включении, сброс в DHCP (`NameServer=null`) при выключении; только Up-адаптеры кроме loopback (IfType 24), GUID через `ConvertInterfaceLuidToGuid`.
- Состояние: **`<keys-dir>/network.json`** (отдельный файл, НЕ `state.json` — тот занят input-lock'ом, `reconcile.rs`), атомарная запись (tmp+rename). На старте (`init`) политика re-применяется. Firewall/DNS-работа — в `spawn_blocking` (COM init per-thread).
- Тесты в файле: валидация доменов/приложений, `DnsShared`, NXDOMAIN/qname roundtrip, `dns_block_remote` (loopback+upstream исключены, остальное блокируется), `plan_rules` WHITELIST/BLACKLIST, `policy_roundtrip`, live `dns_proxy_filters_allowed_and_denied` (ephemeral-порт + mock upstream).

**Компиляция: 15 ошибок lib (17 в test-build). Точный список и план правок:**
1. В `crates/service/Cargo.toml` нет `serde`/`serde_json` (отсюда каскад `cannot find attribute serde`). Добавить в `[dependencies]`: `serde.workspace = true` и `serde_json = "1"` (в workspace `serde` есть, `serde_json` — нет; другие крейты подключают `serde_json = "1"` напрямую).
2. У `Host` нет `keys_dir` (`pub struct Host { auth, audit }`). Добавить `pub keys_dir: PathBuf` в `Host` (`crates/service/src/lib.rs`), заполнить в `listen()` (`keys_dir: cfg.keys_dir.clone()`), и в двух тестах: `crates/service/tests/ping.rs:62` и `crates/master-core/tests/master.rs:84` → `Host { auth, audit, keys_dir: dir.clone() }`.
3. `Policy::is_active` (~стр. 109): `self.mode() == Some(Mode::Whitelist)` → `self.mode() == Mode::Whitelist` (`mode()` возвращает `Mode`, не `Option`).
4. `dns::rcode`/`dns::qname` приватны, а тесты (соседний модуль) их зовут → пометить `pub(super)`.
5. `INetFwRule::SetProtocol` в windows 0.62 принимает **`i32`**, не `NET_FW_IP_PROTOCOL` → `rule.SetProtocol(spec.protocol)?;` и убрать импорт `NET_FW_IP_PROTOCOL`.
6. Возможные добивки после этого (проверить `cargo check`): `GUID::zeroed()` может отсутствовать в `windows-core` (заменить на `GUID::default()`); неиспользуемая константа `PROTO_TCP` (clippy `-D warnings`) — удалить. Затем `cargo fmt --all` и `cargo clippy --workspace --all-targets -- -D warnings`.

**Проверено / НЕ проверено:**
- Без админа проверяются: чистая логика и локальный DNS-прокси (юнит + live на ephemeral-порту). `apply()` firewall в тестах не вызывается, поэтому `cargo test` админа не требует.
- **НЕ проверено живьём** (в этой оболочке нет прав админа): реальный firewall (`INetFwPolicy2`), смена DNS адаптеров, блок прямого 53/853. Вынести в `#[ignore]`/ручной прогон под SYSTEM/админом.

**Ещё НЕ начато (интеграция T16):**
- `master-core::network_call(addr, action, payload) -> Result<String>` (connect→command→close, вернуть текст статуса).
- Tauri-команда `network_control(id, action, payload: String) -> Result<String,String>` (+ capability при необходимости).
- CLI `net <addr> --keys-dir <dir> <action> [args…]` (payload = args через `\n`).
- UI `<dialog>` «Сеть» + кнопка в шапке/карточке (интернет вкл/выкл, режим, textarea доменов/приложений, «Применить», статус). Шаблон — существующий `<dialog id="exec">` в `ui/index.html`/`main.js`.

**Подводные камни T16:**
- Windows Firewall: block-правила перекрывают allow — «блок 53/853» сделан как блок всех адресов, кроме loopback и upstream (иначе прокси не смог бы резолвить).
- Сброс DNS-адаптеров в DHCP при выключении НЕ восстанавливает статический DNS (shortcut; для статики нужно сохранять/возвращать `FirstDnsServerAddress`).
- IPv6-upstream и IPv6-DNS не фильтруются (ограничение, как DoH/DoT).
- `set_filter_mode WHITELIST` с пустым allow-list требует `confirm=true`.
- `Policy` хранит `upstream` и `rules` (имена установленных правил) — для восстановления/удаления после рестарта/сбоя.

---


## 0. Что это и какой контекст

- **TeaSup** — система управления компьютерным классом для Windows 10/11 (13 ПК: 12 ученических + 1 учительский), Rust. Вдохновлена Veyon, но с собственным протоколом (QUIC/TLS 1.3), своим видеотрактом (DXGI + JPEG/FFmpeg), без RFB/VNC.
- **Жёсткие ограничения:** только Windows 10/11; **никаких драйверов ядра** (всё user-space от службы `SYSTEM`); весь сетевой трафик — QUIC/TLS 1.3; аудиопоток, контроль печати, кейлоггер/eSafety и Linux-агент **не нужны**.
- **Документы-источники истины** (читать перед работой):
  - `spec/SPEC-teasup-v1.md` — полная спецификация V1 (стек, модули, протокол, безопасность, критерии приёмки, §8.18.1 — конфигуратор).
  - `TeaSup_Architecture.md` — архитектура (процессы, IPC, QUIC-потоки, модули §8, план §10).
  - `spec/capability-map.md` — карта модулей и порядок сборки.
  - `tasks/todo.md` — 25 задач T1–T25 + доп. T9a/T9b; `tasks/plan.md` — план фаз.
  - `tasks/OPENCODE_MEDIA_REPORT.md` — отчёт по медиа-пути (T10–T12), что именно проверено.
  - `README.md` — пользовательская вводная (частично устарел, см. §6).
  - `AGENTS.md` — правила экономии токенов и маршрутизация скиллов (прочитать обязательно).
- Правила в `AGENTS.md`: перед кодпоиском — Graphify (`graphify query ...`), после правок `graphify update .`; минимальный полный код; скиллы по триггерам (`.opencode/skills/`). Язык общения пользователя — **русский**.

---

## 1. Структура workspace (13 крейтов)

```
E:\TeaSup\
├─ Cargo.toml                # workspace: members = ["crates/*"]
├─ rust-toolchain.toml       # stable, x86_64-pc-windows-msvc
├─ crates/
│  ├─ common/                # ошибки, лимиты, ID, загрузка TOML
│  ├─ crypto/                # Ed25519 identity, self-signed TLS (rcgen), pinning, DPAPI, store
│  ├─ protocol/              # prost + build.rs (protoc-bin-vendored), Envelope/MediaFrame/IpcFrame/FileFrame, codec, module/action consts
│  ├─ transport/             # quinn 0.11 + rustls 0.23 (ring), pinning server/client cert, ALPN teasup/1, framing, send/recv media
│  ├─ ipc/                   # named pipe (tokio), IpcFrame codec, recv_output (медиа до 4 МиБ), SharedRing (file mapping)
│  ├─ discovery/             # mDNS _teasup._udp.local + UDP broadcast 11300
│  ├─ capture/               # DXGI Desktop Duplication (DxgiCapturer) + SyntheticCapturer
│  ├─ video/                 # Encoder/Decoder traits, JpegEncoder/JpegDecoder, FfmpegEncoder (TEASUP_FFMPEG)
│  ├─ service/               # teasup-service: QUIC server, dispatch, --monitor, Windows Service (feature "service")
│  ├─ worker/                # teasup-worker: IPC-клиент, ipc.hello, allow-list, capture monitor
│  ├─ master-core/           # каталог, resolve, WoL, media, Monitor, ping
│  ├─ master/                # Tauri 2 приложение (main + settings окна)
│  └─ cli/                   # teasup-cli (ping/keygen/whoami)
├─ ui/                       # статический фронтенд: index.html + main.js, settings.html + settings.js
├─ spec/, tasks/             # документация
└─ target/                   # сборка (в .gitignore)
```

---

## 2. Что уже работает (проверено)

### 2.1. База (Phase 1, T1–T5) — готово
- **crypto**: Ed25519, подпись/проверка, fingerprint, self-signed X.509 (rcgen), DPAPI (protect/unprotect), store (`save_seed/load_seed/save_der/load_der/load_or_create_identity`).
- **protocol**: protobuf-схемы `proto/teasup/v1/{envelope,media,ipc,files}.proto`, `Envelope {protocol_version, request_id, module, action, body: Request|Response|Event, meta}`, `MediaFrame`, `IpcFrame`, `FileFrame`; кадрирование `[u32 BE len][payload]` с лимитами; константы `module::*`/`action::*` для всех модулей (многие — пока только константы).
- **transport**: QUIC 1 на `quinn` 0.11, TLS 1.3 на `rustls` 0.23 с провайдером **`ring`** (не aws-lc-rs!), mutual pinning (self-signed сертификаты), ALPN `teasup/1`, `connect`, `client_endpoint`, `server_endpoint`, `echo_client/echo_server_stream`, `send_media_once/recv_media_once`.
- **ipc**: named pipe с фреймингом `IpcFrame`, `pipe_name(sid, nonce)`, `connect_client`, `SharedRing` (Windows file mapping) — пока не используется в медиа-пути (медиа идёт кадрами через pipe).

### 2.2. Service / Worker / Master (Phase 2, T6–T9, T9a, T9b) — готово (с оговорками)
- **service**: `teasup-service` слушает QUIC (по умолчанию 11100), dispatch `system.ping/info/hello/sessions` (ответы pong/info/auth.ok/sessions), `serve_connection` (би-стримы с Envelope), **режим `--monitor`** — интерактивный запуск: на каждый capture-запрос поднимает `teasup-worker.exe` в текущей сессии, создаёт named pipe со случайным именем и токеном, проверяет hello, PID клиента pipe и request_id, пересылает MediaFrame в QUIC uni-stream. `default = ["service"]`: `--service` → SCM (`windows-service`: StartPending→Running→Stop), служба использует `%ProgramData%\TeaSup\keys` и `0.0.0.0:11100`. **`auth.hello`** (payload — hex-отпечаток мастера): сверяется с `allowed_masters.txt` в каталоге ключей (строки-отпечатки, `#`; пустой файл — ошибка), без файла — закреплённый мастер из `master.seed`; запросы до `auth.hello` получают `AUTH_DENIED`. `session.rs`: `active_sessions()` (WTS, только WTSActive, без сессии 0), запуск worker в сессии через токен winlogon (`CreateToolhelp32Snapshot` → `OpenProcessToken` → `DuplicateTokenEx` → `CreateProcessAsUserW`, stdin-pipe с токеном, `CREATE_NO_WINDOW`); в `--monitor` — обычный дочерний процесс в текущей сессии. `reconcile.rs`: `Reconcile` — сохранённый режим блокировки ввода в `<keys-dir>/state.json` и супервизор (перезапуск lock-worker'а раз в 1 с при kill/рестарте службы, снятие хуков при unlock); `serve_connection(conn, auth, session, lock)`. `discovery.rs`: responder (UDP 11300 + mDNS `_teasup._udp.local`, id = `COMPUTERNAME-<fp8>`, port, fingerprint; address пустой — получатель берёт реальный IP источника) запускается в `listen()` и пропускается при loopback-listen.
- **worker**: IPC-клиент, `ipc.hello` с session_id+токеном (токен из stdin), `ModuleManager` с allow-list (только сессионные модули: capture, input, clipboard, chat, demo, classroom, desktop, files, windows; host-модули отклоняются с code=-1), обработка `capture.start`/`capture.stop` (DXGI выбранного монитора или синтетика, JPEG по умолчанию, FFmpeg H.264 если задан `TEASUP_FFMPEG`), `capture.monitors` (строки `index|width|height|x|y|primary|name`), отдельная блокирующая задача захвата/кодирования, очередь IPC ёмкостью 1 кадр. `capture.start` payload: `id|MONITOR|CONTROL|width|fps[|monitor]` (`MONITOR`: 64..960, 1..5 fps; `CONTROL`: 320..1920, 1..30 fps; CONTROL кодируется JPEG, MONITOR пробует FFmpeg H.264 с фолбэком на JPEG). `input.inject` — `SendInput` (абсолютные координаты 0..65535, кнопки 1/2/3, колесо, клавиши set 1 scancode + extended), ошибки валидации → code -1; `input.lock`/`input.unlock`/`input.state` — хук-поток (`worker/src/lock.rs`: `WH_KEYBOARD_LL`/`WH_MOUSE_LL`, пропуск injected, `OPAQUE` — topmost чёрное окно на primary-монитор).
- **discovery**: mDNS (`_teasup._udp.local`, TXT id/fp/ver) + UDP broadcast 11300 (`TEASUP?`), объявление содержит поле `address` (заполняется из UDP-источника или mDNS IPv4). **В service responder встроен**; проверен локально (ответ на `TEASUP?` в 127.0.0.1:11300 содержит id/name/port/fingerprint/version).
- **master-core**: `MasterCore` (идентичность мастера, pin сертификата сервиса, пул QUIC-соединений, список агентов), `monitor`/`Monitor` (отдельное соединение, кадры `preview` 480×3, проверка), `control`/`Control` (отдельное соединение, `start_capture("control","CONTROL",1280,15)`, `next_frame`, `input(ControlInput)` → `input.inject`; `ControlInput` — JSON `{kind: mouse_move|mouse_button|wheel|key}` + protobuf `InputEvent`), `set_input_lock(addr, Option<LockMode>)` / `input_lock_state(addr)` (отдельное соединение на запрос; `lock_input`/`unlock_input`/`input_lock_state` — свободные функции), `ping`, `discover_agents` (реальный адрес, без дублей id, не затирает ручные поля), модули `address` (валидация IPv4/IPv6/имени, без порта/URL; MAC нормализация `02:1A:2B:3C:4D:5E`, отклоняет нулевой/мультикаст/широковещательный), `catalog` (JSON в `%APPDATA%\TeaSup\agent-catalog.json`, атомарная запись через `MoveFileExW`), `resolve` (асинхронное разрешение имени на каждое новое соединение), `wol` (102-байтный magic packet, UDP broadcast:9, список интерфейсов через `if-addrs`). После установления соединения (в `connection()` и `monitor()`) отправляет `auth.hello` (`teasup_transport::authenticate`). `discover_agents` сопоставляет найденный ПК также по имени (не только по id), чтобы не дублировать настроенные вручную ПК.
- **service** (input lock): `reconcile.rs` — `Reconcile` хранит желаемый режим блокировки в `<keys-dir>/state.json` (текст `TRANSPARENT`/`OPAQUE`, удаляется при unlock), супервизор (`spawn_supervisor`, тик 1 с) запускает/перезапускает отдельного worker'а с `input.lock` и убивает его при unlock; `serve_connection` маршрутизирует `input.inject` в активный capture-worker (`monitor::request`), а `input.lock/unlock/state` — в `Reconcile`. После kill lock-worker'а или рестарта службы блокировка переустанавливается.
- **master (Tauri 2.13, WebView2)**: окно `main`, окно `settings` (скрыто до вызова), окно `control` (отдельное окно «Управление») и окно `terminal` (xterm.js). Команды: `list_agents`, `add_agent`, `remove_agent`, `get_catalog`, `apply_catalog`, `get_settings`, `set_settings`, `list_interfaces`, `wake_agents`, `ping_agent`, `monitor`, `stop_monitor`, `control`, `control_input`, `stop_control`, `input_lock`, `input_lock_state`, `open_control`, `open_terminal`, `terminal_open`, `terminal_write`, `terminal_resize`, `terminal_close`, `exec_agents`, `discover`, `master_fingerprint`, `open_settings`. `control` — Channel кадров (8 байт pts_us LE + JPEG), `control_input` — `ControlInput` по активному соединению; service маршрутизирует `input.*` в активный capture-worker через pipe (`monitor::request`, реестр активного worker'а, тайм-аут 3 с). `monitor` — до 13 tickets, отмена через oneshot, Channel бинарных пакетов (8 байт pts_us LE + данные).
- **ui**: главное окно — карточки ПК с кнопками Ping / Просмотр / Управление / Включить (WoL); отдельное окно управления `control.html`+`control.js` (canvas, pointermove/down/up, колесо, keydown/keyup по `KeyboardEvent.code` → set 1 scancode, отпускание зажатых клавиш при blur, одна передача `mouse_move` в полёте) и кнопки блокировки ввода («Блокировать ввод», «Блокировать экран», «Разблокировать» + строка состояния); отдельное окно настроек — вкладки «Компьютеры» (добавить/изменить/удалить, адрес/MAC), «Подключение» (discovery, тайм-аут), «Wake-on-LAN» (интерфейс). Декодирование: JPEG через `createImageBitmap`, H.264 через WebCodecs `VideoDecoder` (Annex B, SPS→avc1, canvas). Текст вставляется через `textContent` (защита от XSS).
- **Медиа-путь (T10–T12) проверен на одном ПК:** реальный рабочий стол DXGI (1440×900) → worker → IPC → service → QUIC → MasterCore → две карточки WebView2 (одна JPEG, одна H.264), 480×300. Детали и точные команды — в `tasks/OPENCODE_MEDIA_REPORT.md`.

### 2.3. Тесты и текущий статус
- `cargo test --workspace` — 72 теста проходят (10 интерактивных/требующих SYSTEM/живого бинарника помечены `#[ignore]`); среди новых: `AUTH_DENIED` до hello, недоверенный ключ, `allowed_masters.txt` с привилегиями, pipe ACL/PID, discovery-анонс, список/выбор монитора и `capture.monitors` через worker, `control_pump_emits_frames`, маппинг `SendInput` и `ControlInput` JSON/proto, `input.inject` без активного worker (`no active capture session`), `LockMode`/`input.state`/невалидный `input.lock`, `Reconcile` (persisted → pending, invalid → unlocked), `terminal.*` (ConPTY roundtrip, exec stdout/stderr/exit/truncate/timeout, privileged-only).
- CONTROL + inject (25.12.2026): `desktop_control_roundtrip` (`#[ignore]`, интерактивно) проходит — 1280×800 JPEG CONTROL-кадр и доставка `input.inject` до worker (`unknown mouse button` для кнопки 9); `teasup-cli preview --mode CONTROL --width 1280 --fps 15 --frames 3` — ок. Реальная инъекция мыши/клавиатуры и ручной e2e в окне управления не проверялись.
- Input lock (25.12.2026): `desktop_input_lock_roundtrip` (`#[ignore]`, интерактивно) проходит — `input.state` = `unlocked`, `input.lock TRANSPARENT` → `locked:TRANSPARENT`, unlock → `unlocked`, `input.lock OPAQUE` → `locked:OPAQUE`, unlock → `unlocked`, `state.json` удалён. Не проверялись вручную: реальное проглатывание физической клавиатуры/мыши, прохождение инъекции при активной блокировке, kill worker → переустановка хуков супервизором, визуальный чёрный экран OPAQUE, worker из Session 0.
- Мультимонитор (25.12.2026): `capture::monitors()` + `DxgiCapturer::with_monitor(i)`, `capture.monitors` в worker (в `service --monitor` — через короткоживущий worker), `teasup-cli monitors` и `teasup-cli preview --monitor N`. На ПК с одним монитором: список `0|1440|900|0|0|1|\\.\DISPLAY1`, preview монитора 0 отдаёт 480×300 JPEG, несуществующий монитор завершает поток ошибкой. Мультимонитор не требуется (в кабинете один монитор на ПК, решение пользователя 25.12.2026); выбор монитора в UI не делаем.
- Терминал T15 (25.12.2026): ConPTY-сессия получает вывод и эхо (`conpty_shell_roundtrip`), `exec` собирает stdout/stderr/exit и обрезает вывод (`exec_*`), privileged-only (`terminal_requires_privileged_master`), live `terminal_exec_roundtrip` и `terminal_interactive_roundtrip` (`#[ignore]`) проходят; `teasup-cli exec` вернул stdout/stderr/код 3 и записал `audit.log` (хэш скрипта, exit). Не проверялись кликами окно терминала и таблица массовой команды, 13 ПК, запуск под SYSTEM.
- `cargo fmt --all -- --check` и `cargo clippy --workspace --all-targets -- -D warnings` — чисто.
- `node --check ui/main.js ui/settings.js` — ок.
- `teasup-master.exe` стартует, окно «TeaSup Master» открывается.
- `desktop_monitor_roundtrip` (интерактивно, один ПК) — проходит: 480×300 JPEG через новый pipe ACL, PID-check и `auth.hello`.

### 2.4. Запуск для ручной проверки (Windows, интерактивный PowerShell)
```powershell
cargo build --workspace --locked
# Служба в интерактивном режиме (обязательно в пользовательской сессии, не Session 0):
.\target\debug\teasup-service.exe --monitor --listen 127.0.0.1:11100 --keys-dir target/preview-test
# Мастер (во втором окне, тот же каталог ключей):
$env:TEASUP_MASTER_KEYS = (Resolve-Path target/preview-test).Path
.\target\debug\teasup-master.exe
```
- H.264 (опционально): `python -m pip install --only-binary=:all: --no-deps --target target/ffmpeg-test imageio-ffmpeg==0.8.2`, затем `$env:TEASUP_FFMPEG = (Resolve-Path 'target/ffmpeg-test/imageio_ffmpeg/binaries/*.exe').Path`. По умолчанию — JPEG.
- Интерактивные тесты (требуют собранных бинарников в `target/debug`): `cargo test -p teasup-capture desktop_dxgi -- --ignored --nocapture`; `cargo test -p teasup-master-core desktop_monitor_roundtrip -- --ignored --nocapture`; H.264: `$env:TEASUP_TEST_AVC='1'` + `TEASUP_FFMPEG`.

---

## 3. Что осталось сделать (открытые задачи, по приоритету)

> Полные формулировки, acceptance и verify — в `tasks/todo.md`. Ниже — суть и подсказки.

### A. Довести Phase 2/3 до конца (сначала это)
1. **T6 (служба как Windows Service по-настоящему).** Сделано в коде (25.12.2026): WTS-диспетчер (`session.rs`: `active_sessions`, запуск worker в сессии через токен winlogon по `CreateProcessAsUserW`, stdin-pipe с токеном), явный SDDL DACL pipe + `PIPE_REJECT_REMOTE_CLIENTS` + сверка PID клиента pipe, `auth.hello` с allow-list, `default = ["service"]`, `--service` → SCM с `%ProgramData%\TeaSup\keys` и `0.0.0.0:11100`. **Осталось проверить на стенде:** `sc create/start/stop TeaSupService`, реальный захват экрана worker'ом, запущенным из Session 0 в пользовательскую сессию под SYSTEM (для этого нужны права администратора; unit-тест `winlogon_pid_is_session_scoped` помечен `#[ignore]` — требует SYSTEM). TLS-слой принимает один закреплённый сертификат мастера; несколько мастеров из `allowed_masters.txt` пройдут `auth.hello`, но не TLS — при необходимости расширить `server_endpoint` до списка. Маршрутизация capture в SCM-режиме сделана (25.12.2026): при `session = None` целевая сессия берётся из `session::active_sessions()` на каждый запрос (первая активная; нет сессии — ответ `no active session`); проверено запуском `teasup-service` без `--monitor` на loopback.
2. **Встроить discovery в service** — сделано (25.12.2026): `discovery.rs` (`start` → UDP responder + mDNS, id `COMPUTERNAME-<fp8>`, порт и fingerprint из ключа/сокета; `address` пустой — получатель берёт IP источника). Пропускается при listen на loopback. Не проверено: mDNS-обнаружение в реальном LAN.
3. **T10–T12 (мониторинг):**
   - 13 ПК одновременно (сейчас 1–2 на одном ПК);
   - мультимонитор не требуется: в кабинете один монитор на ПК (решение пользователя 25.12.2026); выбор монитора в UI не делаем;
   - проверка смены разрешения, `ACCESS_LOST` recovery, secure desktop, два физических монитора;
   - монитор `MONITOR` 480×3 + `CONTROL` 1280×15 (JPEG) работают на одном ПК;
   - `SharedRing` для медиа (сейчас пайп-кадры до 4 МиБ; ок для 2–5 fps, для CONTROL понадобится кольцо/сжатие);
   - H.264: сейчас FFmpeg CLI запускается на каждый независимый кадр — для CONTROL нужен долговременный энкодер; HW (NVENC/QSV/AMF) не подтверждён;
   - бюджет CPU/фактический FPS на 13 ПК не измерялись.
4. **T13 CONTROL + inject — сделано в коде (25.12.2026), не проверено вручную.** Профиль `capture` CONTROL (`id|CONTROL|320..1920|1..30`), `input.proto`, `SendInput` в `worker/src/input.rs`, маршрутизация `input.*` в активный worker (`service/src/monitor.rs`: `Active`/`pending`/`request`), `MasterCore::control`/`ControlInput`/`send_input`, Tauri `open_control`/`control`/`control_input`/`stop_control`, окно `ui/control.{html,js}`. Осталось: реальная проверка мыши/клавиатуры в окне, координаты относительно виртуального экрана (сейчас нормализованные 0..65535 по primary-монитору), длительный H.264-энкодер для CONTROL (сейчас JPEG), SharedRing.
5. **T14 input lock — сделано в коде (25.12.2026), частично проверено.** `lock.rs` в worker (хук-поток + OPAQUE-оверлей), `reconcile.rs` в service (`state.json` + супервизор), команды `input.lock/unlock/state` в service (не в `monitor::request`), `MasterCore`/Tauri/UI (кнопки в окне управления). Live-тест lock/unlock TRANSPARENT и OPAQUE проходит. Осталось вручную: убедиться, что физические клавиатура/мышь блокируются, а `input.inject` учителя проходит; убить lock-worker и увидеть переустановку; проверить OPAQUE визуально и на стенде. LL-хуки `WH_KEYBOARD_LL`/`WH_MOUSE_LL` в потоке с message loop; пропуск injected-событий (`LLKHF_INJECTED`/`LLMHF_INJECTED`); `TRANSPARENT` (без окна) и `OPAQUE` (topmost borderless overlay); reconciliation `state.json` — блокировка переживает перезапуск worker; ограничение: secure desktop/Ctrl+Alt+Del не перехватируются без драйвера (задокументировать).

### B. Phase 5 — P1-модули (после A; каждый — отдельный модуль с namespace-командами)
6. **T15 terminal (SYSTEM) — сделано в коде (25.12.2026), проверено локально на одном ПК.** `service/src/terminal.rs`: `CreatePseudoConsole` + `CreateProcessW` с `PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE` (важно: атрибуту передаётся сам HPCON, не указатель), `open/write/resize/close`, `exec` через временные файлы (stdout/stderr до 64 КБ на поток, тайм-аут 1..600 с), санитизированное окружение, uni-stream `terminal/<id>`; allow-list с `privileged`, `audit.log` (хэш скрипта, exit); `master-core`: `terminal_open`/`TerminalSession`/`terminal_exec`/`terminal_write|resize|close`; Tauri: окно `terminal` (xterm.js в `ui/vendor/`), массовая команда `exec_agents` с таблицей в главном окне; CLI `exec`. Тесты: ConPTY roundtrip, exec (stdout/stderr/exit/truncate/timeout), privileged-only, live `terminal_exec_roundtrip`/`terminal_interactive_roundtrip` (`#[ignore]`). Осталось: клик-проверка окна терминала/таблицы, 13 ПК, запуск под SYSTEM. Интерактивная сессия переживает обрыв связи: `terminal.attach` переигрывает scrollback (до 256 КБ) и продолжает вывод, UI переподключается до 5 раз, `DETACH_TTL` 10 мин убивает брошенную сессию.
7. **T16 net-control — В РАБОТЕ (подробно §0.1):** `crates/service/src/network.rs` написан (firewall COM `INetFwPolicy2` + DNS-прокси 127.0.0.1:53 + редирект DNS адаптеров + чистая логика + тесты), `network.proto`, ветка `module::NETWORK`, состояние в `<keys-dir>/network.json` (не `state.json`). Сейчас **не компилируется** — 15 ошибок, точный план правок в §0.1. Осталось: починить компиляцию, прогнать тесты, затем master-core `network_call` / Tauri / CLI / UI «Сеть»; firewall/DNS живьём не проверены (нужен админ/SYSTEM).
8. **T17 traffic**: ETW (`Microsoft-Windows-Kernel-Network`/TCPIP/DNS) + `GetExtendedTcpTable`/`GetExtendedUdpTable` + DNS-кэш, байты; `traffic.watch/snapshot/clear/history`; панель «Трафик» в UI.
9. **T18 files**: QUIC `files/<transfer_id>` (FileBegin/Chunk/End), service↔worker IPC, ФС-операции в worker, `safeJoin`, SHA-256, политика конфликтов, `open_after`, сбор по маске/рекурсии/исключениям, `locked`/retry, сортировка `<сбор>/<дата>/<ФИО|hostname>/`.
10. **T19 classroom**: окно «Введите ФИО» (topmost, опц. блокировка ввода), `register_submit`, имя вместо hostname везде; «Поднять руку» (`help_request/help_clear`), бейдж/очередь/звук.
11. **T20 desktop**: `launch_app` (ShellExecute/токен пользователя, пресеты), `open_url`, `cobrowse_apply` + связка с WHITELIST «только этот домен».
12. **T21 windows**: `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)` (или polling 1–2 с), `foreground_changed`, `get_icon` (PNG, кэш по icon_hash), `list`, `close` (WM_CLOSE), `kill` (TerminateProcess).
13. **T22 Exhibit + annotations**: `Student→Master(relay)→Students` без перекодирования (`demo.show`, `switch_source`, `pause`), overlay `WS_EX_LAYERED|WS_EX_TRANSPARENT|WS_EX_TOPMOST`, `demo.annotate/clear_annotations`.
14. **T23 clipboard**: sync текста/PNG (~10 МиБ, seq-дедуп) в `CONTROL`, `set_blocked` (`AddClipboardFormatListener` + `EmptyClipboard`), опц. блок Ctrl+C/V в LL-хуке, `state.json`.
15. **T24 power-session**: `power.reboot/power_off` (`InitiateSystemShutdownExW`), `power.logoff` (`WTSLogoffSession`), `power.lock_workstation` (`LockWorkStation` в worker).
16. **T25 layout-groups**: Room Layout (2D drag-drop, snap, zoom, JSON по device_id) + подгруппы ПК (команда применяется к группе).

### C. Phase 6 — P2 (потом)
`usb` (USBSTOR `Start`=4 watchdog 3 с + eject SetupAPI + медиа), `chat`, базовый Demo `Master→Students`, `recorder` (FFmpeg mux), installer (MSI/WiX/NSIS), подпись, автообновление; «тесты/опросы» — одна строка на далёкое будущее.

---

## 4. Важные технические замечания и подводные камни

### Окружение
- Windows (win32), PowerShell. `git`, `node` v26, `npm` 12, `cargo`/`rustc` **1.100.1** (`x86_64-pc-windows-msvc`), Python 3.11.
- **Нет** `protoc`, `cmake`, `cl`, `nmake`, `ffmpeg` в PATH. `protoc` решён через `protoc-bin-vendored`. FFmpeg — только внешним exe через `TEASUP_FFMPEG` (или imageio-ffmpeg в `target/ffmpeg-test`).
- **rustls работает на `ring`** (в Cargo.toml: `default-features = false, features = ["ring","std","logging"]`; quinn: `features = ["runtime-tokio","rustls-ring","log"]`). Не переключать на `aws-lc-rs` без cmake/nasm.
- Версии: tokio 1.55, quinn 0.11.12, rustls 0.23.49, rcgen 0.13, prost 0.13, protoc-bin-vendored 3, windows 0.62, ed25519-dalek 2, tauri 2.13 / tauri-build 2.8, mdns-sd 0.23, if-addrs 0.16, jpeg-encoder 0.7, image 0.25.
- **Tauri:** первый билд ~6 мин; WebView2 159 установлен. Нужны `crates/master/icons/icon.ico` (иначе tauri-build падает) и `capabilities/default.json` (окна `main`, `settings`). `tauri.conf.json` использует `"withGlobalTauri": true` — JS обращается к `window.__TAURI__.core`.
- **PowerShell:** нет heredoc `<<`; python-скрипты писать во временный файл. Кириллицу в файлах писать только через инструменты write/edit (UTF-8): строки, записанные через PowerShell, теряли её в `?`. Вывод консоли PowerShell может показывать кириллицу кракозябрами — это не значит, что файл испорчен (проверять `grep`/`read`).
- **Graphify:** `graphify-out/graph.json` есть; после правок кода — `graphify update .`; перед поиском — `graphify query`/`path`/`explain` (правила в `AGENTS.md`).
- **Скиллы** в `.opencode/skills/` (rust-async-patterns, tauri-architecture, write-rust-tests, find-bugs, security-and-hardening и т.д.) — читать по триггерам из `AGENTS.md`. Плагин Ponytail активен (минимальный код).
- `OmniRoute` — **не трогать** (решение пользователя; шаблон в `omniroute-setup.md`).
- В workspace глобальные переменные: `TEASUP_MASTER_KEYS` (каталог ключей мастера), `TEASUP_FFMPEG`, `TEASUP_TEST_AVC`.

### Безопасность/долги (важно для продолжения)
- **Named pipe DACL** — сделано (25.12.2026): `ipc::pipe::create_server` задаёт SDDL `D:P(A;;GA;;;SY)(A;;GA;;;BA)(A;;GA;;;<SID процесса>)`, `reject_remote_clients(true)`; `pipe::client_pid` сверяется с PID запущенного worker в `service::monitor`.
- **Аутентификация приложения (`auth.hello`/allow-list мастеров)** — сделано на уровне приложения (25.12.2026): `teasup_transport::authenticate` шлёт hex-отпечаток мастера, service сверяет с `allowed_masters.txt` или закреплённым мастером, до hello — `AUTH_DENIED`; master-core и cli проходят hello. Ограничение: TLS-verifier по-прежнему принимает ровно один закреплённый сертификат мастера (multi-master TLS — отдельная задача).
- **Discovery** — сделано (25.12.2026): responder в `service::listen`; `discover_agents` в master-core не дублирует ПК, сопоставляя также имя.
- **Worker запуск в Session 0**: `--monitor` в интерактивной сессии; для SCM нужно WTS-имя сессии и токен winlogon (см. T6).
- **Reconciliation `state.json`** — сделано для input lock (25.12.2026): `<keys-dir>/state.json` хранит `TRANSPARENT`/`OPAQUE`, `service::reconcile::Reconcile` раз в секунду проверяет lock-worker'а и перезапускает его при kill; на старте службы `Reconcile::new` читает файл и супервизор поднимает worker. Не проверено вживую: kill worker → переустановка. Блокировка не покрывает secure desktop/UAC/Ctrl+Alt+Del.
- **`ui` security**: данные агента вставляются через `textContent` (уже сделано). CSP в tauri.conf = null (для dev).
- **`monitor` max tickets 13**, один активный просмотр на агента (второй capture.start к тому же сервису отклоняется, см. `OPENCODE_MEDIA_REPORT`).

### Код: что где искать
- Точка входа службы: `crates/service/src/main.rs`; `lib.rs` (`ServiceConfig`, `dispatch`, `serve_connection`, `input_dispatch`, `run`, `run_interactive`, `listen`); `monitor.rs` (запуск worker, pipe, пересылка MediaFrame, реестр `Active` и `request` для `input.inject`); `reconcile.rs` (input lock state.json + супервизор); `terminal.rs` (ConPTY-сессии, `exec`, аудит); `network.rs` (T16 net-control — firewall/DNS-прокси, **WIP, см. §0.1**); `auth.rs` (allow-list с `privileged`); `audit.rs` (`audit.log`); `svc.rs` (Windows Service, feature `service`).
- Точка входа worker: `crates/worker/src/main.rs`; `lib.rs` (`is_allowed`, `dispatch`, `hello_frame`, `serve_stream`); `input.rs` (`SendInput`); `lock.rs` (хук-поток `WH_KEYBOARD_LL`/`WH_MOUSE_LL`, `OPAQUE`-оверлей); `monitor.rs` (Options `id|MONITOR|CONTROL|width|fps[|monitor]`, DXGI/JPEG, `capture.start/stop`).
- `crates/capture/src/lib.rs` — `monitors()` (`MonitorInfo`), `DxgiCapturer::with_monitor` (ленивая инициализация, `AcquireNextFrame`/`ReleaseFrame`, `ACCESS_LOST` reset, staging-текстура, пропуск кадров с `LastPresentTime == 0`) и `SyntheticCapturer`.
- `crates/cli/src/main.rs` — `ping`, `monitors <addr>`, `preview <addr> [--monitor N] [--width] [--fps] [--frames]`.
- `crates/master-core/src/{lib,address,catalog,resolve,wol}.rs` — см. §2.2. Тесты — `crates/master-core/tests/master.rs`.
- `crates/master/src/main.rs` — Tauri команды; `ui/settings.{html,js}` — конфигуратор; `ui/{index.html,main.js}` — главное окно; `ui/control.{html,js}` — управление; `ui/terminal.{html,js}` — терминал; `ui/vendor/` — вендоренный `@xterm/xterm@6.0.0` + `@xterm/addon-fit@0.11.0` (ESM `xterm.mjs`/`addon-fit.mjs`, `xterm.css`, MIT), без сборщика и CDN.
- `crates/discovery/src/lib.rs` — broadcast (`TEASUP?` → JSON с `address`) + mDNS.
- `crates/protocol/src/constants.rs` — все `module::*`/`action::*` (namespace для будущих модулей уже есть).

---

## 5. Проверка и стиль

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
node --check ui/main.js; node --check ui/settings.js; node --check ui/control.js
```

Интерактивные тесты (25.12.2026, проходят на одном ПК под пользователем): `cargo test -p teasup-master-core desktop_control_roundtrip -- --ignored --nocapture`; `cargo test -p teasup-master-core desktop_input_lock_roundtrip -- --ignored --nocapture` (кратковременно блокирует физический ввод и показывает чёрный экран).
- Новый модуль: константа в `protocol`, реализация в `crates/modules/mod-<name>` (или отдельный крейт), регистрация в `ModuleManager` service/worker, команды в Tauri (`master-core` + `master`), UI.
- Протестировать: unit на валидацию/логику + интеграционный на localhost (как `service/tests/ping.rs`, `master-core/tests/master.rs`).
- Интерактивные тесты помечать `#[ignore]` и описывать ручной запуск.

---

## 6. Замечания к документации (что подправить)

- 25.12.2026: README обновлён (конфигуратор, служба, auth/allow-list, сценарий запуска), `tasks/todo.md` — отметки Checkpoint Foundation, частичное состояние T6/T10–T12 и запись в Progress Log.
- `tasks/todo.md`: T6 формально не отмечен (нужна проверка SCM/WTS на стенде). Checkpoint Phase 2 и Monitor ждут 13 ПК / SCM.

---

## 7. Предложения по порядку работ (рекомендация)

1. Закоммитить текущее (T9a/T9b) и обновить README/чекбоксы.
2. Доделать T6: WTS-диспетчер, ACL pipe, auth.hello allow-list. Это фундамент для всех модулей.
3. Встроить discovery в service (responder + mDNS register) — чтобы 13 ПК находились сами.
4. Довести 13-ПК мониторинг (T10–T12): мультимонитор, CONTROL-профиль, SharedRing, длительный энкодер; замеры.
5. T13 (inject) → T14 (lock) — MVP-закрытие (управление + блокировка).
6. P1-модули по одному (T15→T25), каждый с тестами и UI-панелью; приоритет — terminal, net-control (WHITELIST), traffic, files, classroom.
7. P2 (usb/chat/demo/recorder/installer).

**Риски:**
- FFmpeg/аппаратные кодеки в окружении отсутствуют; H.264 проверен только libx264 (imageio-ffmpeg). Не полагаться на HW-путь без реального теста.
- ETW/`GetExtendedTcpTable` привязка «поток→процесс» неточна для коротких соединений (учитывать в traffic).
- User-space блокировка не покрывает secure desktop/UAC/Ctrl+Alt+Del — это осознанное ограничение; не пытаться обойти драйвером.
- WHITELIST/DNS-фильтрация обходится DoH/DoT/прямыми IP — документировать; защита от включения с пустым allow-list обязательна.
- Tauri-окно `settings` и формы не проверялись кликами (только запуск main и синтаксис JS).
- Реальный LAN-стенд (13 ПК, WoL-пробуждение, смена IP, подмена ключа) не проверялся.

## Обновление T16: компиляция и защитная блокировка

- Исправлены зависимости, поле Host.keys_dir, типы Windows API и видимость тестовых функций. DNS-прокси принимает адрес upstream с портом для тестового сервера.
- Изменение сетевой политики через network.* временно отключено, включая восстановление политики при первом запросе. network.status доступен привилегированному мастеру.
- Причины: существующий код сбрасывает статический DNS адаптеров в DHCP, меняет системные настройки брандмауэра без сохранения исходных значений и не обеспечивает надёжный откат при частичном отказе. Необходимо хранить и восстанавливать исходную конфигурацию адаптеров и профилей, обеспечить восстановление после сбоя и тестировать на выделенном стенде Windows.
- Команды master-core, Tauri, CLI и UI для T16 остаются открытыми. Сетевой модуль не готов к применению на компьютерах класса.

## T16: журнал исходных настроек (следующий этап)

Добавлен `crates/service/src/network_recovery.rs`: модель исходного DNS (автоматический или статический) и трёх профилей firewall, сохранение журнала перед изменениями, повторяемое восстановление через backend, сохранение журнала при частичном отказе. Windows backend читает настройки через GetInterfaceDnsSettings и INetFwPolicy2, содержит операции восстановления. Команды T16 по-прежнему заблокированы: этот код пока не подключён к жизненному циклу службы, не выполняет автоматическое восстановление при запуске и не проверен на стенде. Проверка повторного восстановления использует mock и не меняет сетевые настройки Windows.

Перед включением T16 необходимо: собрать полный набор GUID изменяемых адаптеров, сохранить снимок до первого изменения и восстановить при запуске/ошибке; проверить защиту от коллизий имён правил и повторного удаления, точный возврат DHCP/static и профильного DNS, недоступные адаптеры, аварийное завершение, правила групповых политик и права доступа к журналу; протестировать на отдельной VM со снимком. GetInterfaceDnsSettings поддерживается с Windows 10 build 19041. Интеграция master-core/Tauri/CLI/UI остаётся открытой.

## T16: подключение журнала — текущее состояние

- При запуске `listen` проверяется `network-recovery.dpapi`; при наличии выполняется попытка восстановления до открытия QUIC. Журнал защищён DPAPI текущей учётной записи, повреждённый или недоступный журнал не удаляется.
- В `commit` перед первым применением собираются снимки активных адаптеров и профилей, проверяется отсутствие конфликтующих правил и записывается журнал. При ошибке применения или записи политики выполняется восстановление.
- Удалённое изменение политики по-прежнему отключено. Нельзя включать его до реализации повторных изменений и отключения политики, фиксации полного набора адаптеров без гонки между снимком и применением, корректного отката состояния DNS-прокси/правил и защиты файла и каталога журнала от подмены и повторного использования. DPAPI сам по себе не предотвращает повторное использование старого файла.
- SCM сейчас сообщает Running до завершения асинхронного запуска и не обрабатывает ошибку `run`; необходимо исправить это перед проверкой ошибок старта службы.
- План проверки: `tasks/T16_WINDOWS_STAND.md`. Фактическое изменение firewall/DNS на стенде ещё не проверялось.

**Уточнение:** автоматическое восстановление при запуске заблокировано: при обнаружении журнала запуск возвращает ошибку, поскольку DPAPI не предотвращает повторную подстановку ранее созданного файла. Функция восстановления и тест с mock подготовлены, но подключать реальное автоматическое выполнение можно только после проверки защищённого каталога, ACL и механизма против повторного использования.

## SCM и защита от повторного использования — обновление

- SCM теперь получает Running только после сигнала готовности от службы (включая открытие сокета). Ошибка старта и неожиданное завершение переводят службу в Stopped с ненулевым кодом; добавлены проверки готовности.
- Добавлена модель `ReplayGuard` и `restore_guarded`: журнал выполняется только при совпадении ожидаемого поколения, после успеха поколение закрывается. Тестируется на mock, в реальный запуск и изменение политики не подключена.
- **Не готово:** защищённое хранилище поколения и каталог журнала с подтверждёнными ACL, защита от подмены ссылок, конкурентного доступа и отката хранилища. Без этого anti-replay не является гарантией. Реальное автоматическое восстановление и удалённые изменения сети остаются заблокированы; при наличии журнала `listen` возвращает ошибку.
- До включения проверить SCM на реальном Windows-стенде: время StartPending, Stop во время старта, ошибку инициализации и прерывание работы.

## T16: сохраняемый счётчик поколений

- Добавлен `GenerationStore` в `crates/service/src/network_recovery.rs`: явная инициализация, запись маркера с DPAPI, резервирование поколения до изменения сети, эксклюзивная блокировка и атомарная замена маркера. Тесты проверяют сохранение после повторного открытия, отклонение повторного журнала и взаимное исключение.
- **Не считать это готовой защитой:** хранилище принимает уже доверенный каталог; создание и проверка защищённых ACL, защита предков пути и reparse points не реализованы. При подмене или откате каталога сам маркер может быть подставлен целиком. Store не подключён к службе, автоматическое восстановление и применение сетевой политики остаются заблокированы.
- В текущей среде Windows-токен не повышен; `sc.exe query TeaSupService` возвращает 1060 (служба не установлена). Настоящая проверка SCM/SYSTEM и ACL остаётся задачей отдельного стенда с административным доступом.

## T16: защищённое хранилище и запуск SCM

- Добавлен `secure_recovery_dir.rs`: каталог `%SystemRoot%\System32\TeaSupNetworkRecovery` создаётся с защищённым DACL только для SYSTEM и Administrators и владельцем SYSTEM. Открытие существующего каталога проверяет владельца, DACL и отсутствие reparse point; дескрипторы каталога и системного родителя удерживаются без разрешения удаления.
- При запуске через SCM `run_scm` создаёт или проверяет каталог, открывает DPAPI-счётчик и сверяет ожидаемое поколение с журналом. Несовпадение или отсутствие ожидаемого журнала останавливает запуск; совпадение вызывает восстановление до сигнала готовности. Журнал и счётчик должны быть защищены от отката вместе с родительским системным каталогом. Администратор и SYSTEM входят в доверенную границу.
- `network::commit` подготавливает снапшот, проверяет коллизии правил, резервирует поколение и записывает журнал до применения. Удалённое изменение политики всё ещё заблокировано: повторное изменение/отключение и полный откат приложения не готовы.
- Тесты проверяют отказ при неподходящем ACL существующего каталога и поведение маркера/журнала на mock. Реальный SCM/SYSTEM, допустимость ACL на различных конфигурациях, восстановление DNS/firewall и все аварийные точки не проверены. См. `tasks/T16_WINDOWS_STAND.md`. Эта среда не имеет повышенного токена, TeaSupService не установлена.
- Для полноценной защиты нужно проверить безопасность всех предков системного каталога на конкретной машине и реализацию ACL/reparse на стенде. Не считать тесты в пользовательском контексте подтверждением защиты от локального атакующего.

## T16: повторное применение и отключение — передача OpenCode

Рабочее дерево содержит незакоммиченные изменения T16, включая работу предыдущих этапов. `network.rs`: при изменении или отключении действующей политики сначала выполняется защищённое восстановление исходного снимка, очищается рабочее состояние и сохраняется нейтральная политика. Для следующей активной политики создаётся новый снимок с новым поколением; при ошибке применения выполняется откат через журнал. DNS перенаправляется только для адаптеров, вошедших в снимок; возврат всех адаптеров в DHCP удалён. Для политики без общего запрета исходящих подключений сохранён существующий default outbound профилей Windows Firewall. `status.blocked` больше не показывает активную блокировку для не применённой политики.

`network_recovery.rs`: тест двух последовательных поколений моделирует применение и восстановление автоматического и статического DNS, различных исходных состояний профилей и принадлежащих TeaSup правил. Также остаются тесты отказа восстановления, повторного запуска и защиты от воспроизведения. Выполнены `cargo fmt --all`, `cargo check -p teasup-service`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features` и `graphify update .`; тесты DPAPI выполнялись вне ограниченной песочницы. Игнорируемые стендовые тесты не запускались.

**Ограничения и следующий шаг:** удалённые изменяющие `network.*` команды по-прежнему намеренно закрыты в dispatch. Проверка выше использует модель ОС, а не реальные изменения DNS и Windows Firewall; службу SYSTEM, SCM, ACL и отказоустойчивость на реальном стенде на этом этапе не проверяли. Следовать `tasks/T16_WINDOWS_STAND.md` на отдельной Windows VM с правами администратора, консольным доступом и снимком VM: проверить первое применение, несколько изменений, отключение, обе конфигурации DNS, различные исходные профили, ошибки и перезапуски во всех фазах. Переход через исходное состояние не атомарен и временно снимает политику; новые или изменившиеся адаптеры после снимка не перенаправляются. Это необходимо учесть до открытия удалённых команд. Отдельно проверить восстановление при ошибке сохранения, при исчезновении адаптера и при сбое между выделением поколения и записью журнала; несогласованное состояние должно оставаться закрытым и требовать вмешательства администратора.

## T16: подготовка испытаний Windows-стенда

Проведена проверка доступной среды: текущий токен не состоит в роли администратора; существование отдельной VM, её снимка и консоли гипервизора не подтверждено. Запрос модели компьютера через CIM вернул Access denied; доступная служба TeaSupService не обнаружена в текущем сеансе. Следовательно, реальное изменение и восстановление DNS/firewall и запуск службы через SCM не проводились; наличие или отсутствие привилегий вне этого сеанса не установлено.

Собрана служба `cargo build -p teasup-service --features service`. Повторно выполнен `cargo test -p teasup-service --all-features` вне песочницы: 31 unit-тест и 6 интеграционных тестов прошли, один SYSTEM-тест пропущен. Тесты восстановления используют модель Windows backend и не подтверждают фактическое изменение DNS, Firewall, ACL или запуск через SCM.

В `tasks/T16_WINDOWS_STAND.md` исправлена инструкция: `teasup-service.exe` для SCM необходимо запускать с `--service`. Добавлен пример регистрации только для отдельной VM без существующей одноимённой службы, а также уточнено, что удалённые изменяющие команды закрыты и для live-проверки политики необходим отдельный безопасный стендовый механизм запуска. Не включать удалённые команды ради теста. Для продолжения нужны доступ к изолированному Windows-стенду, административный токен, подтверждённый снимок VM и доступ к консоли гипервизора. Сохранить исходные настройки и результаты каждого испытания по стендовому плану.

## T16: локальный механизм испытаний политики

Добавлен отдельный `teasup-network-stand`, требующий feature `network-stand` (по умолчанию выключена), подтверждающий аргумент и токен LocalSystem. Удалённый dispatch не изменён и по-прежнему отклоняет все изменяющие команды. Утилита использует тот же `commit`, защищённый каталог, DPAPI, маркер и журнал, что служба; каталог и счётчик должны быть предварительно созданы службой от LocalSystem. Администратор под своей учётной записью для этого не подходит: DPAPI имеет пользовательскую область.

Сценарий сохраняет активные DNS и firewall, применяет две фиксированные тестовые политики и отключает их, сравнивает восстановленные DNS и профили и проверяет отсутствие созданных правил. Ошибки приводят к попытке восстановления по журналу; аварийное завершение оставляет журнал для восстановления при старте SCM. Проверка не гарантирует, что VM изолирована и снимок существует, не проверяет отключённые/появившиеся адаптеры и сторонние правила, не вводит управляемые точки аварий и не заменяет проверку SCM после падения. Переход между политиками не атомарен.

Добавлена общая эксклюзивная блокировка жизненного цикла защищённого каталога на всё время работы службы или стендового процесса; при конкуренции запуск отклоняется. Стенд и операции сетевой политики теперь открывают существующий защищённый каталог без его создания, что не оставляет пустой неподготовленный каталог до первого запуска SCM. В `tasks/T16_WINDOWS_STAND.md` добавлены сборка, запуск через разовую задачу LocalSystem, сравнения и порядок действий после ошибок. Автоматически настройки этой машины не менялись.

Проверено: `cargo fmt --all`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features`, `graphify update .`; новый тест блокировки проходит. Запуск без подтверждающего аргумента отклонён, запуск с ним из обычного сеанса отказал по проверке LocalSystem до доступа к настройкам. Реальный запуск от LocalSystem, DNS/firewall и SCM на изолированной VM ещё не выполнялся. Следующий шаг — стенд по инструкции, включая принудительные остановки в разных фазах, ACL, правила, DHCP/static и перезапуск службы; до успешной проверки удалённые команды не открывать.
