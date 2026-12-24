# Veyon 4.11.7 — Полный технический аудит

> Объект аудита: каталог `E:\TeaSup\veyon` — исходный код **Veyon 4.11.7** («Virtual Eye On Networks»), кроссплатформенной системы управления компьютерными классами (мониторинг и дистанционное управление рабочими станциями учеников).
> Лицензия: **GPL-2.0-or-later**. Автор/владелец: Tobias Junghans / Veyon Solutions. Апстрим: `github.com/veyon/veyon`.
> Язык: C++ (C++17) на фреймворке **Qt** (по умолчанию Qt6, поддерживается Qt5). Система сборки — **CMake** (≥ 3.18). Версия зафиксирована в `CMakeLists.txt` (`VERSION_MAJOR 4 / VERSION_MINOR 11 / VERSION_PATCH 7`).
> Объём первичного кода (без `3rdparty`): ~525 файлов / ~66 400 строк.

Документ описывает технический стек, структуру репозитория, архитектуру и **техническую реализацию всех подсистем и функций**: ядро, протоколы, безопасность, серверный прокси, службу ОС, воркеры, master-приложение, все плагины, CLI, конфигуратор, сборку/упаковку/CI и тесты.

---

## 0. Краткое резюме (executive summary)

- **Назначение.** Veyon — ПО для преподавателя (master) и компьютеров учеников (управляемые узлы). Позволяет видеть экраны всех машин в реальном времени, транслировать экран преподавателя (демонстрация), удалённо управлять вводом, блокировать рабочие столы, рассылать текстовые сообщения, выключать/перезагружать машины, делать скриншоты, передавать файлы, запускать программы и открывать сайты, управлять сессиями пользователей.
- **Архитектура.** Многопроцессная, клиент-серверная. На машине ученика работают системная **служба** (`veyon-service`), которая для каждой сессии (пользователя/рабочего стола) запускает процесс **`veyon-server`** (VNC-прокси + аутентификация + контроль доступа + хост фич). Тяжёлые операции выполняются в изолированных процессах **`veyon-worker`**. Преподаватель работает в **`veyon-master`**. Есть **`veyon-cli`** и **`veyon-configurator`**.
- **Протокол.** Собственный вариант **RFB (VNC)** с добавленным типом безопасности **`rfbSecTypeVeyon = 40`** и собственным типом сообщения **`41`** для «фич». Аутентификация — **RSA-4096** (подпись challenge ключевым файлом / logon-пара логин-пароль, зашифрованная открытым ключом сервера / токен). Поверх «голого» RFB-канала (без TLS в базовой поставке).
- **Сеть/порты.** Veyon-сервер `11100`, внутренний VNC `11200(+sessionId)`, менеджер фича-воркеров `11300(+sessionId)`, демо-сервер `11400`. Все настраиваются.
- **Расширяемость.** Модульные **плагины** (Qt-плагины, `MODULE`), ABI-несовместимы между версиями (контроль build-version). Плагины делятся на платформенные (windows/linux), фича-плагины, плагины-каталоги компьютеров, backend-плагины групп пользователей и пр.
- **Ключевые зависимости 3rdparty (git-submodules).** `ultravnc` (VNC-сервер Windows), `x11vnc` (VNC-сервер Linux), `libvncserver` (статические библиотеки), `libfakekey`, `interception` + `ddengine` (эмуляция ввода Windows), `kldap`/`kldap-qt5` (LDAP), `qthttpserver` (WebAPI).

---

## 1. Технический стек

### 1.1. Языки и рантайм
- **C++17** (в `CMakeLists.txt` выставляется стандарт C++17). Активно используются `std::atomic`, `std::function`, `std::is_same`, шаблоны, умные указатели Qt (`QSharedPointer`, `QWeakPointer`), `QPointer`.
- **Qt**: поддержка **Qt6 (по умолчанию) и Qt5** (опция сборки). Модули: `QtCore`, `QtGui`, `QtWidgets`, `QtNetwork`, `QtDBus` (Linux), `QtConcurrent`, `QtSvg`, `QtTest` (тесты), `LinguistTools` (переводы). На Qt6 частично используются новые API (`QStyleHints`, `beginFilterChange`/`endFilterChange`, `QEvent` API), с ветвлениями `QT_VERSION` для совместимости с Qt5.
- **Бинарный протокол** — Qt `QDataStream` (версия потока `Qt_5_5`) для сериализации `QVariant`.

### 1.2. Система сборки
- **CMake ≥ 3.18**, модульная структура: корневой `CMakeLists.txt` + подкаталоги (`core`, `server`, `service`, `worker`, `master`, `cli`, `configurator`, `plugins`, `tests`, `nsis`, `translations`). Вспомогательные модули в `cmake/modules/` (в т.ч. `BuildVeyonPlugin.cmake`).
- Опции сборки (см. корневой `CMakeLists.txt`): выбор Qt5/Qt6, включение/выключение компонентов (Service, Server, Worker, Master, CLI, Configurator), встроенные/внешние `libvncserver`, `WITH_LDAP`, `WITH_WEBAPI`, отладочные опции (`VEYON_DEBUG`), статическая линковка.
- Генерация `veyonconfig.h` (макрос `VEYON_VERSION`), `config.h`.
- **Bundled LibVNC**: проект может собирать `libvncserver` статически (submodule `3rdparty/libvncserver`) либо использовать системный.

### 1.3. Внешние зависимости
- **Qt** (Core/Gui/Widgets/Network/DBus/Concurrent/Svg/Test), **OpenSSL** (крипто: RSA-4096, SHA-512, OAEP), **zlib**/libjpeg (для VNC), **LDAP** (`kldap`) при `WITH_LDAP`, **PAM** (Linux, для logon-аутентификации), **X11**/`libfakekey`/`x11vnc` (Linux), **WinAPI/WTS** (Windows), **Interception/ddengine** (низкоуровневый ввод Windows).

### 1.4. 3rdparty (git submodules, `.gitmodules`)
| Submodule | Назначение |
|---|---|
| `3rdparty/ultravnc` | VNC-сервер (Windows), встраивается для захвата экрана/инъекции ввода |
| `3rdparty/x11vnc` | VNC-сервер (Linux/X11) |
| `3rdparty/libvncserver` | Базовая RFB-библиотека (статические сборки) |
| `3rdparty/libfakekey` | Эмуляция нажатий клавиш X11 |
| `3rdparty/interception` | Драйвер-перехватчик ввода Windows |
| `3rdparty/ddengine` | Низкоуровневый движок инъекции ввода (DuplicateInput/DirectInput) |
| `3rdparty/kldap`, `3rdparty/kldap-qt5` | LDAP-клиент (Qt6/Qt5 варианты) |
| `3rdparty/qthttpserver` | HTTP/HTTPS-сервер для WebAPI-плагина |

### 1.5. Сборка/CI/упаковка
- **GitHub Actions** (`.github/workflows/build.yml`): матрица сборки (в т.ч. RHEL 8, Fedora 44 и др.), артефакты пакетов.
- **Nix** (`flake.nix`): воспроизводимая сборка, полный список зависимостей.
- **NSIS** (`nsis/veyon.nsi.in`): установщик Windows.
- **Переводы** (`translations/`): Qt Linguist (`.ts` → `.qm`), интеграция с Transifex (`.tx/`).
- **`.ci/`**: вспомогательные скрипты CI.

---

## 2. Структура репозитория

```
veyon/
├── CMakeLists.txt            # корневая сборка, версия, опции, поиск зависимостей
├── cmake/modules/            # BuildVeyonPlugin.cmake и пр.
├── core/                     # общая библиотека veyon-core (фундамент: протокол, крипто, конфиг, плагины)
├── server/                   # veyon-server: VNC-прокси, аутентификация, контроль доступа, хост фич
├── service/                  # veyon-service: системная служба, порождает veyon-server на сессию
├── worker/                   # veyon-worker: изолированные процессы для «фич»
├── master/                   # veyon-master: GUI преподавателя
├── cli/                      # veyon-cli: командная строка (Config/Feature/ServiceControl/Shell/Plugin команды)
├── configurator/             # veyon-configurator: GUI-настройка
├── plugins/                  # все плагины (см. §7)
│   └── platform/{common,linux,windows}
├── 3rdparty/                 # submodules (ultravnc, x11vnc, libvncserver, interception, ddengine, kldap, qthttpserver, libfakekey)
├── tests/                    # unit-тесты + libFuzzer-харнессы
├── translations/             # .ts/.qm
├── nsis/                     # установщик Windows
├── android/                  # сборочные файлы Android (экспериментально)
├── .ci/ .github/ .tx/        # CI, GitHub Actions, Transifex
├── flake.nix                 # Nix-сборка
└── .gitmodules
```

**Объём первичного кода (без 3rdparty):** `core` ~152 файла / ~17 546 строк; `plugins` ~243 / ~33 724; `master` ~51 / ~5 672; `server` ~18 / ~1 603; `configurator` ~17 / ~1 438; `cli` ~11 / ~1 118; `worker` ~5 / ~214; `service` ~1 / ~18.

---

## 3. Компоненты и многопроцессная модель

| Исполняемый файл | Роль | Запуск |
|---|---|---|
| `veyon-service` | Системная служба (Windows SCM / Linux systemd+logind). Управляет сессиями, порождает `veyon-server` для каждой сессии. | Автостарт при загрузке ОС |
| `veyon-server` | На сессию: VNC-прокси к локальному VNC-серверу, аутентификация (RSA), контроль доступа, хостинг фич, порождает `veyon-worker` под фичи | Службой, по одной копии на сессию |
| `veyon-worker` | Изолированный процесс на одну «фичу» (для потенциально опасных/долгих операций). Соединяется с менеджером воркеров по localhost-TCP | `veyon-server` (через FeatureWorkerManager) |
| `veyon-master` | GUI преподавателя: сетка мониторинга, панели, тулбар фич | Пользователь-преподаватель |
| `veyon-cli` | Командная строка: настройка, управление службой, запуск фич, shell | Вручную/скрипты |
| `veyon-configurator` | GUI настройки конфигурации | Пользователь/админ |
| `veyon-auth-helper` | Вспомогательный процесс аутентификации (`Component::AuthHelper`) | По необходимости |

Единая «точка входа» в каждом процессе — конструктор `VeyonCore` (см. §4), который инициализирует платформу, конфигурацию, логирование, переводы, тему, крипто, плагины, менеджеры и фичи. `VeyonCore` — процессный синглтон (`VeyonCore::instance()`), доступный статически (`config()`, `featureManager()`, `pluginManager()`, `platform()`, `filesystem()`, `sessionId()`…).

### 3.1. Сессии и мультисессионность
- `VeyonCore::initSession()` определяет `m_sessionId`: из переменной окружения `VEYON_SESSION_ID`, иначе из платформенного session id, иначе `DefaultSessionId` (0), когда мультисессионный режим выключен. Session id прибавляется к базовым портам, поэтому **каждая сессия получает свой набор портов** (`base + sessionId`).
- Служба отслеживает вход/выход/подключение пользователей (Windows WTS API, Linux logind/D-Bus), запускает/останавливает `veyon-server` на сессию, чистит «осиротевшие» процессы, санитизирует переменные окружения сессии перед запуском сервера.

---

## 4. Ядро (`core`) — фундамент

`core` — статическая/разделяемая библиотека `veyon-core`, от которой зависят все компоненты. Ключевые подсистемы:

### 4.1. `VeyonCore` — синглтон и инициализация
Файлы: `core/src/VeyonCore.{h,cpp}`.
- Конструктор `VeyonCore(QCoreApplication*, Component, appComponentName)` выставляет `s_instance` и последовательно вызывает:
  1. `initPlatformPlugin()` — загружает платформенный плагин (windows/linux) — реализация `PlatformPluginInterface`.
  2. `initConfiguration()` — создаёт `VeyonConfiguration` (JSON-store, системная область).
  3. `initSession()` — вычисление `sessionId`.
  4. `initLogging(appComponentName)` — `Logger`.
  5. `initLocaleAndTranslation()` — локализация, загрузка переводов.
  6. `initUi()` — стиль (Fusion/Native), светлая/тёмная схема, QSS.
  7. `initCryptoCore()` — `CryptoCore`.
  8. `initAuthenticationCredentials()` — `AuthenticationCredentials`.
  9. `initPlugins()` — `PluginManager`, `PlatformPluginManager`.
  10. `initManagers()` — `UserGroupsBackendManager`, `NetworkObjectDirectoryManager`, `BuiltinFeatures`.
  11. `initFeatures()` — `FeatureManager`.
  12. `initSystemInfo()`.
  После — сигнал `initialized()`.
- Статические аксессоры для всех менеджеров (`config()`, `cryptoCore()`, `pluginManager()`, `platform()`, `builtinFeatures()`, `featureManager()`, `networkObjectDirectoryManager()`, `filesystem()`, `authenticationCredentials()`).
- `setupApplicationParameters()` — org/domain/app name, атрибуты Qt (`AA_ShareOpenGLContexts`, для Qt5 — `AA_UseHighDpiPixmaps`).
- Макросы логирования `vDebug()/vInfo()/vWarning()/vCritical()` — через `Logger`, обрезают `Q_FUNC_INFO`.
- `initAuthentication()` — инициализация аутентификации (keyfile/logon).

### 4.2. Конфигурация
Файлы: `VeyonConfiguration.{h,cpp}`, `VeyonConfigurationProperties.h`, `Configuration/{LocalStore,JsonStore,Store}.{h,cpp}`.
- **`VeyonConfiguration`** — объект конфигурации (`Configuration::Object`), состоит из свойств, объявленных макросом `FOREACH_CONFIG_PROPERTY` в `VeyonConfigurationProperties.h`. Это **полный перечень всех ключей** (порты, интервалы обновления, качество изображения, цвета, каталоги, флаги фич, аутентификация, контроль доступа, WebAPI, LDAP и т.д.).
- **Хранилища**: `LocalStore` — нативное хранилище (Windows — **реестр**, `Registry64`, области System/User; иначе — нативная платформа) и `JsonStore` — JSON-файл (используется, например, для шаблонов и пользовательских настроек).
- `upgrade()` реализует миграции конфигурации между версиями (4.2 → … → 4.11), добавляя/переименовывая ключи.
- Пользовательские настройки master (`UserConfig`, см. §8) — отдельный `JsonStore` в области User.

### 4.3. Криптография и аутентификация
Файлы: `CryptoCore.{h,cpp}`, `AuthenticationCredentials.{h,cpp}`, `AuthenticationProxy.{h,cpp}`, `RfbVeyonAuth.{h,cpp}`, `VncServerProtocol.cpp`.
- **`CryptoCore`**: RSA-**4096**, дополнение **EME-PKCS1-OAEP** (шифрование), подпись **EMSA3-SHA512**; генерация/загрузка ключей, подпись и проверка challenge. Встроенная пара ключей по умолчанию: `:/core/default-pkey.pem` (для «из коробки»).
- **Типы аутентификации** (`RfbVeyonAuth::Type`): `KeyFile` (клиент подписывает 128-байтовый challenge приватным ключом; сервер проверяет публичным), `Logon` (имя пользователя + пароль; пароль шифруется открытым ключом сервера, OAEP), `Token` (демо/одноразовые сценарии).
- **`AuthenticationCredentials`** — хранит/подгружает ключи и токены; `AuthenticationProxy` — абстракция источника учётных данных для клиента.
- **Собственный тип безопасности RFB**: `rfbSecTypeVeyon = 40` (см. §5).

### 4.4. Протокол RFB/Veyon и сообщения
Файлы: `VncConnection.{h,cpp}`, `VncClientProtocol`, `VncServerProtocol`, `VeyonConnection.{h,cpp}`, `VeyonServerProtocol`, `VariantArrayMessage.{h,cpp}`, `VariantStream.{h,cpp}`, `FeatureMessage.{h,cpp}`, `SocketDevice.{h,cpp}`.
- **RFB-клиент `VncConnection`**: собственный многопоточный RFB-клиент. Качество/частота кадров управляются `setQuality()`, `setUpdateInterval()`, `setScaledSize()`, `setPresentCompleteUpdates()`. Сигналы `framebufferUpdated`, `framebufferUpdateComplete`, `framebufferSizeChanged`, `stateChanged`.
- **`VeyonConnection`**: надстройка над `VncConnection`, добавляет приём/передачу **`FeatureMessage`** (тип RFB-сообщения **41** — `FeatureMessage::RfbMessageType`).
- **`FeatureMessage`**: `featureUid (UUID)` + `command (QString)` + полезная нагрузка `QVariantMap`. Сериализация — `VariantArrayMessage`.
- **`VariantArrayMessage` / `VariantStream`**: бинарная упаковка массива `QVariant`. Формат: **big-endian** длина, лимиты (max ~32 МБ для обычных сообщений, ~64 КБ для auth-сообщений). `VariantStream` валидирует типы при чтении (защита от вредоносных данных): лимиты `MaxByteArraySize` 16 МБ, `MaxStringSize` 64 КБ, `MaxContainerSize` 1024, `MaxCheckRecursionDepth` 3; чтение через `startTransaction`/`rollbackTransaction` с проверкой перед реальным разбором.
- **`SocketDevice`**: `QIODevice`-адаптер над нативным сокетом (диспетчер чтения/записи), используется для интеграции VNC-библиотек.

### 4.5. Дерево фич и плагинов
Файлы: `Feature.{h,cpp}`, `FeatureManager.{h,cpp}`, `Plugin.{h,cpp}`, `PluginManager.{h,cpp}`, `PluginInterface.h`, `FeatureProviderInterface.h`, `PlatformPluginInterface.h`, `BuiltinFeatures.{h,cpp}`, `CommandLinePluginInterface.h`.
- **`Feature`** — описание функции: `uid (UUID)`, `name`, `displayName`, `displayNameActive`, `description`, `iconUrl`, `parentUid` (для под-фич), `flags` (`Flag::Mode`, `Flag::Action`, `Flag::Option`, `Flag::Master`, `Flag::Meta`, `Flag::Checked`, …), список плагинов-провайдеров.
- **`FeatureManager`** — реестр всех фич из всех плагинов; `features()`, `relatedFeatures(uid)`, `startFeature(master, feature, interfaces)`, `stopFeature(...)`, `controlFeature(...)` (отправка команды), `handleFeatureMessage(...)` (приём). **Режимные** фичи при старте проставляют `setDesignatedModeFeature()` на интерфейсах (для серверного «принудительного режима»).
- **`PluginManager`** — загрузка Qt-плагинов из `pluginDir()`, проверка **build-version** (ABI), метаданные (`Plugin::Uid`, `version()`, `name()`, `description()`, `vendor()`, `copyright()`).
- **`PluginInterface`** — базовый интерфейс плагина; **`FeatureProviderInterface`** — интерфейс провайдера фич (`startFeature/stopFeature/controlFeature/handleFeatureMessage/activeFeatures`); **`PlatformPluginInterface`** — платформенные функции (сессии, ввод, пользователи, сервис, файловая система, screen).
- **`BuiltinFeatures`** — доступ к встроенным фичам: `monitoringMode()` (режим мониторинга), `accessControlProvider()`, `desktopAccessDialog()` и др.

### 4.6. Контроль доступа
Файлы: `AccessControlProvider.{h,cpp}`, `AccessControlRule.h`.
- Правила доступа: разрешение/запрет подключения по пользователю/группе/адресу; «только локально», «запретить доступ к локальному компьютеру», список разрешённых IP. Используется и на серверной стороне (проверка клиента), и для самого master (`accessControlForMasterEnabled`).

### 4.7. Модели данных
Файлы: `Computer.{h,cpp}`, `NetworkObject.{h,cpp}`, `NetworkObjectModel`, `NetworkObjectDirectory.{h,cpp}`, `NetworkObjectDirectoryManager`, `ComputerControlInterface.{h,cpp}`, `ComputerListModel.h`.
- **`Computer`** — value-объект (uid, имя, host, mac, локация).
- **`NetworkObject`/`NetworkObjectDirectory`** — абстракция дерева «локации → компьютеры»; провайдеры (builtin/LDAP) реализуют `NetworkObjectDirectory`.
- **`ComputerControlInterface`** — живое соединение с одним компьютером (обёртка `VeyonConnection`): `start(scaledFramebufferSize, updateMode, authProxy)`, режимы `UpdateMode` (Disabled/Basic/Monitoring/Live/FeatureControlOnly), сигналы `framebufferUpdated/framebufferSizeChanged/stateChanged/userChanged/activeFeaturesChanged`, отправка фича-сообщений, `weakPointer()`.
- **`ComputerListModel`** — роли/перечисления списка компьютеров (UidRole, StateRole, UserLoginNameRole, FramebufferRole, ControlInterfaceRole…).

### 4.8. `FeatureWorkerManager`
Файлы: `core/src/FeatureWorkerManager.{h,cpp}`, `VeyonWorkerInterface.h`.
- Серверный менеджер, который по запросу фичи **порождает процесс `veyon-worker`** и слушает localhost-TCP `featureWorkerManagerPort() + sessionId()` (по умолчанию 11300+session).
- `FeatureWorkerManagerConnection` (в `worker/`) — соединение воркера с менеджером: шлёт init-сообщение с `featureUid`, при потере связи процесс воркера завершается (`exit(0)`).

### 4.9. Логирование, файловая система, скриншоты
- **`Logger`**: уровни `Nothing/Critical/Error/Warning/Info/Debug` (по умолчанию `Warning`), переменная `VEYON_LOG_LEVEL`; ротация файлов (лимит 100 МБ, 10 файлов), максимальный размер сообщения 16 384, каталог по умолчанию `%TEMP%`.
- **`Filesystem`**: `safeJoin`/`isSafePathComponent` (защита от path traversal), `expandPath/shrinkPath`, `ensurePathExists`, пути приватного/публичного ключа, каталог скриншотов, пути к бинарникам server/worker; сигнал `screenshotDirectoryModified`.
- **`Screenshot`**: объект PNG-скриншота с метаданными (User/Host/Date/Time), `take(ComputerControlInterface)` захватывает кадр, `constructFileName(...)`.

### 4.10. Мониторинг-режим
Файл: `MonitoringMode.{h,cpp}` — встроенная фича «режим мониторинга»: передаёт с сервера на master сведения о пользователе, полном имени, session id, списке экранов, минимальном интервале обновления кадров, версии приложения, аптайме сессии, имени/адресе клиента, метаданных, идентичности пользователя; поддерживает «гостевые» идентичности (префикс/суффикс).

---

## 5. Серверный прокси (`server`)

Компонент `veyon-server` — «сердце» управляемого узла: RFB-прокси между клиентом (master/WebAPI/Demo/RemoteAccess) и локальным VNC-сервером, плюс аутентификация, контроль доступа и диспетчеризация «фич» в воркеры.

### 5.1. Файлы
`server/src/`: `main.cpp`, `VncServer.{h,cpp}`, `VncProxyServer.{h,cpp}`, `VncProxyConnection.{h,cpp}`, `VeyonServerProtocol.{h,cpp}`, `ComputerControlServer.{h,cpp}`, `ComputerControlClient.{h,cpp}`, `ServerAuthenticationManager.{h,cpp}`, `ServerAccessControlManager.{h,cpp}`, `VncServerClient.{h,cpp}`, `VncClientProtocol`.

### 5.2. `ComputerControlServer`
Главный объект сервера (`VeyonServerInterface`). В конструкторе создаёт:
- **`VncProxyServer`** — публичный слушатель. Адрес привязки: `QHostAddress::LocalHost`, если `localConnectOnly()` **или** включён запрет доступа к локальному компьютеру (`accessControlProvider().isAccessToLocalComputerDenied()`), иначе `QHostAddress::Any`; порт — `veyonServerPort()` (по умолчанию **11100**).
- **`VncServer`** — внутренний VNC-сервер (собственный бэкенд-плагин), слушает `vncServerPort()` (**11200**+sessionId), к нему подключается прокси.
- **`FeatureWorkerManager`** — менеджер фича-воркеров (порт 11300+sessionId).
- **`ServerAuthenticationManager`** — аутентификация клиентов.
- **`ServerAccessControlManager`** — контроль доступа + `DesktopAccessDialog` (запрос подтверждения у пользователя на экране).
- Дополнительно: `m_allowedIPs`, `m_failedAuthHosts` (учёт неудачных попыток), `SystemTrayIcon` (индикатор), настройка исключения брандмауэра.
- Обрабатывает `FeatureMessage` (см. §5.6) и завершение по запросу службы.

### 5.3. `VncProxyServer` и `VncProxyConnection`
- **`VncProxyServer`** принимает TCP-подключения на 11100 и на каждого клиента создаёт `ComputerControlClient` (наследник `VncProxyConnection`).
- **`VncProxyConnection`** — «мост» между клиентским сокетом и сокетом к внутреннему VNC-серверу (`vncServerSocket()`): двусторонняя перекачка RFB-трафика. Ограничивает буферы (`MaximumReadBufferSize`), ведёт таблицу размеров клиент→сервер сообщений RFB (`rfbFramebufferUpdateRequest`, `rfbKeyEvent`, `rfbPointerEvent`, `rfbXvp`), имеет таймеры повторов (`clientRetryTimer`, `serverRetryTimer`) и таймер рукопожатия (`handshakeTimer`).
- Разделяет два «протокола»: **`serverProtocol`** (к клиенту — Veyon-аутентификация/контроль доступа) и **`clientProtocol`** (к локальному VNC-серверу — с его паролем).

### 5.4. `VeyonServerProtocol` и `VncServerProtocol`
- `VncServerProtocol` (в `core`) реализует конечный автомат RFB-рукопожатия: `Protocol → SecurityInit → AuthenticationTypes → Authenticating → AccessControl → FramebufferInit → Running` (+ Close/Closing).
- `VeyonServerProtocol` расширяет его Veyon-аутентификацией: объявляет кастомный security type **40** (`rfbSecTypeVeyon`), согласует типы из `supportedAuthTypes()`, обрабатывает auth-сообщения (`processAuthenticationMessage`), переход к контролю доступа (`processAccessControlMessage`), затем перенаправляет пост-аутентификационный трафик (включая feature-сообщения типа **41**) во внутренний VNC-сервер/`FeatureManager`.
- `VncServerClient` хранит состояние: `AuthState {Init, Challenge, Password, Token, Successful, Failed}`, `AccessControlState {Init, Successful, Pending, Waiting, Failed}`, имя пользователя, адрес, challenge.

### 5.5. Аутентификация и контроль доступа
- **`ServerAuthenticationManager::supportedAuthTypes()`**: `KeyFile`, если `authenticationMethod()==KeyFileAuthentication`; `Logon`, если `==LogonAuthentication`; плюс `Token`, если у `authenticationCredentials()` есть token-креденшелы. `processAuthenticationMessage()` реализует соответствующий обмен (challenge/подпись, logon-пара, token).
- **`ServerAccessControlManager::addClient()`**:
  - `KeyFile`/`Logon` → `performAccessControl(client)` — проверка по правилам `AccessControlProvider` (пользователь/группа/IP); может уйти в `Pending/Waiting` с показом `DesktopAccessDialog` пользователю на экране; результат — `Successful/Failed`.
  - `Token` → сразу `Successful` (демо-сценарии).
  - Неизвестный тип → отказ.
  - `removeClient()` — очистка при отключении.

### 5.6. `ComputerControlClient` — клиентская сессия
- Держит `m_serverProtocol` (грань к клиенту: auth/access + приём сообщений) и `m_clientProtocol` (грань к внутреннему VNC-серверу с его паролем).
- `receiveClientMessage()` — читает очередное RFB/feature-сообщение от клиента; `setMinimumFramebufferUpdateInterval()` — троттлинг частоты кадров (клиент просит сервер обновлять экран не чаще интервала).
- **Feature-сообщения** маршрутизируются: `FeatureMessage` → `FeatureManager::handleFeatureMessage(...)`, который запускает/прокидывает команду к соответствующему `veyon-worker` (или исполняет серверную часть фичи). Ответы воркеров возвращаются клиенту.

### 5.7. Порты и безопасность (server)
- Слушает **11100** (может быть ограничен loopback при `localConnectOnly`/запрете локального доступа).
- Аутентификация RSA-4096 (KeyFile/Logon/Token), контроль доступа по правилам + подтверждение на экране, учёт неудачных аутентификаций по хостам, список разрешённых IP, минимизация поверхности (loopback для внутреннего VNC).

### 5.8. `VncServer`-обёртка, лимиты и завершение
- **`VncServer : QThread`** — обёртка над VNC-сервер-плагином. В конструкторе генерирует **случайный внутренний VNC-пароль** (`CryptoCore::generateChallenge().toBase64().left(MAXPWLEN)` → `authenticationCredentials().setInternalVncServerPassword()`), выбирает плагин `VncServerPluginInterface` по `supportedSessionTypes()` (совместимость с текущим типом сессии) и приоритету (`config.vncServerPlugin()` либо флаг `ProvidesDefaultImplementation`). `serverBasePort()` = `configuredServerPort()` плагина (>0) иначе `vncServerPort()` (11200); `serverPort()` = `serverBasePort()+sessionId`. `run()` блокирующе вызывает `plugin->runServer(port, password)`; завершение потока (`finished`) → `QCoreApplication::quit()`.
- **Лимиты прокси** (`VncProxyConnection`): `HandshakeTimeout=30 000` мс (закрывает залипшие хендшейки), `MaximumReadBufferSize`/`MaximumPendingWriteSize=64 МБ` (защита от медленного пира), `ClientSyncInterval=500` мс, `ProtocolRetryTime=250` мс. **`ServerConnectionLimit`** (по умолчанию **128**, минимум 1) — при превышении новые сокеты `abort()`+`deleteLater()`.
- `ComputerControlClient::receiveClientMessage()`: перехватывает RFB-тип **41** (`FeatureMessage`) → `ComputerControlServer::handleFeatureMessage(this)` (сервер разбирает `FeatureMessage` и передаёт в `FeatureManager`); для `rfbFramebufferUpdateRequest` при заданном минимальном интервале отбрасывает слишком частые **инкрементальные** запросы (троттлинг частоты кадров).
- `VncProxyConnection` прозрачно проксирует RFB-поток реального VNC-сервера клиенту после успешной Veyon-аутентификации, встраивая feature-сообщения; `receiveServerMessage` разбирает ответы VNC-сервера и форвардит клиенту.
- Уведомления: `showAuthenticationMessage`/`showAccessControlMessage` через `SystemTrayIcon` (в worker-сессии пользователя), кэш FQDN (`QtConcurrent`), лимиты по хостам.

---

## 6. Системная служба и мультисессионность (`service`)

`veyon-service` — привилегированный демон (Windows LocalSystem / Linux root), который на каждую пользовательскую сессию поднимает отдельный `veyon-server` и управляет их жизненным циклом.

### 6.1. Точка входа
`service/src/main.cpp`: `VeyonCore core(&app, Component::Service, "Service")`; запуск через `PlatformServiceFunctions::runAsService(...)` с `ServiceEntryPoint`, который платформенно реализуется `WindowsServiceCore` (Windows) или `LinuxServiceCore` (Linux).

### 6.2. Windows — `plugins/platform/windows/WindowsServiceCore.cpp`
- Регистрация/работа через **Service Control Manager** (`SC_HANDLE`): `runAsService()`, `isRegistered/isRunning/start/stop/install/uninstall/setStartMode`.
- Выделяет сессию 0 (`PlatformSessionFunctions::DefaultSessionId`), сопоставляет консольную сессию.
- **`manageServerInstances()` / `manageServersForAllSessions()` / `manageServerForConsoleSession()`** — по списку активных сессий (WTS API через `WtsSessionManager`) запускает/останавливает `veyon-server` для каждой сессии; чистит «осиротевшие» процессы.
- Событие завершения `Global\SessionEventVeyon` (учитывается и UltraVNC); `waitForServerShutdownRequest()`; `ServiceActionDelay=10000`, `ServiceWaitSleepInterval=1000`.
- `SasEventListener` — программный SAS (`SendSAS`) для экранов входа; `DesktopInputController` — инъекция клавиш при logon.
- `WindowsServerProcess` — запуск процессов сервера по сессиям.

### 6.3. Linux — `plugins/platform/linux/LinuxServiceCore.cpp`
- Интеграция с **systemd + logind через D-Bus**: отслеживание сессий (`LinuxSessionFunctions`, `State/Class/Type/DesktopEnvironment`), запуск `LinuxServerProcess` на сессию.
- **`LinuxSessionEnvironment`** — критичная безопасность: формирует очищенное окружение для root-сервера (X11), удаляя контролируемые пользователем toolkit/desktop/XDG-переменные (защита от инъекции кода в root-процесс, напр. GTK-модуль из `~/.config`), нужные значения сохраняются с префиксом `VEYON_SESSION_ENV_`; канонизирует адрес D-Bus session bus.
- **Привилегированный auth-helper** (`auth-helper/`): D-Bus-служба `io.veyon.AuthHelper` (object `/io/veyon/AuthHelper`, method `Authenticate`) поверх PAM — выносит работу с учётными данными из непривилегированного сервера. Есть `input-helper/` (блокировка ввода в Wayland).
- `AuthenticationLimiter` — ограничение частоты попыток аутентификации; `AuthHelperTimeout=15000`.

### 6.4. Мультисессионная модель
- `sessionId` (env `VEYON_SESSION_ID` / платформенный / 0) прибавляется к базовым портам → у каждой сессии свой `veyon-server` на своих портах (`11100+sid`, `11200+sid`, `11300+sid`).
- Служба отслеживает вход/выход/подключение пользователей и согласованно поднимает/гасит серверы, предотвращая утечки процессов.

### 6.5. `ServiceDataManager`, systemd и запуск сервера по сессиям
- **`ServiceDataManager`** (`plugins/platform/common`): `QThread` с `QLocalServer` (пользовательский доступ). Генерирует токен (`generateChallenge().toHex()`), передаёт его каждому запущенному серверу через окружение; серверы по `QLocalSocket`+`VariantArrayMessage` читают/пишут общие данные (сверка токена; напр. общее состояние `AuthenticationLimiter`).
- **Точка входа службы** (`service/src/main.cpp`): `VeyonCore(Component::Service,"Service")` → `platform().serviceFunctions().runAsService(VeyonServiceControl::name(), []{ manageServerInstances(); })`. Один бинарник = служба Windows и systemd-демон Linux.
- **systemd**: `service/veyon.service.in` (`ExecStart=…/bin/veyon-service`, `Type=simple`, `Restart=always`, `After/Wants network-online.target dbus systemd-logind`, `WantedBy=multi-user.target`). D-Bus-активация сервера: `server/data/io.veyon.veyon-server.service.in` (для Wayland-порталов).
- **Windows** запускает сервер в сессии через `WindowsCoreFunctions::runProgramInSession` с токеном `winlogon.exe` (нужны `SE_ASSIGNPRIMARYTOKEN_NAME`, `SE_INCREASE_QUOTA_NAME`); уборка «осиротевших» серверов (`WTSEnumerateProcesses`+`terminateProcess`); событие завершения `Global\SessionEventVeyon` (до 10 мс между сигналами, grace 5 с, затем `TerminateProcess`).
- **Linux** `LinuxServerProcess`: `QProcess` с очищенным окружением; на Wayland (Qt6) — drop привилегий (`setuid` в `setChildProcessModifier`) либо D-Bus-активация (`kioclient exec`/`gio launch io.veyon.veyon-server.desktop`) при отсутствии host-portal Registry ≥ 1.20; остановка — `SIGINT`→`SIGTERM`→`SIGKILL` рекурсивно по дереву процессов.

---

## 7. Плагины (`plugins`)

### 7.1. Общая модель плагинов
- **Нет `.json`-метаданных**: идентификация — в C++ через `Q_PLUGIN_METADATA(IID "io.veyon.Veyon.Plugins.<Name>")`, `Q_INTERFACES(...)` и виртуальные методы `PluginInterface` (`uid()`, `version()`, `name()`, `description()`, `vendor()`, `copyright()`, `flags()`).
- Основные интерфейсы (в `core/src`): `PluginInterface` (метаданные/флаги, `Plugin::Flags`), `FeatureProviderInterface` (фичи: `featureList`, `startFeature`, `stopFeature`, `controlFeature`, `handleFeatureMessage` для master/server/worker), `VncServerPluginInterface` (`runServer`, `configuredServerPort`, `configuredPassword`…), `PlatformPluginInterface` (7 семейств функций ОС), `NetworkObjectDirectoryPluginInterface`, `UserGroupsBackendInterface`, `CommandLinePluginInterface`, `ConfigurationPagePluginInterface`.
- **Сборка** (`plugins/CMakeLists.txt`): `file(GLOB ...)` + `add_subdirectory` в алфавитном порядке; условия — в каждом подкаталоге. `BuildVeyonPlugin.cmake` собирает как `MODULE` и проверяет build-version (ABI).
- **Порядок/группы**: платформенные (`platform/{windows,linux}`), VNC-бэкенды (`vncserver/{external,headless,ultravnc-builtin,x11vnc-builtin,pipewire}`), фича-плагины (demo, remoteaccess, screenlock, powercontrol, textmessage, usersessioncontrol, screenshot, desktopservices, filetransfer), каталоги (builtindirectory, ldap), группы (systemusergroups), управление ключами (authkeys), webapi, testing.

### 7.2. Фича-плагины

**Demo** (`plugins/demo`) • UID `1b08265b-…`. Трансляция экрана (демонстрация).
- Фичи: `Demo` (Mode), `FullScreenDemo`/`WindowDemo` (Meta), `ShareOwnScreenFullScreen/Window`, `ShareUserScreenFullScreen/Window` (Mode), `DemoServer` (Session|Service|Worker), под-фича `2aca1e9f-…`.
- **`DemoServer : QTcpServer`** — ретранслятор: подключается к локальному VNC-серверу, согласует RFB-сессию и рассылает обновления кадрового буфера demo-клиентам (кэш/очередь FBU, `epochId()`, `DefaultBandwidthLimit=100`, лимиты качества 0/6/9, авто-регулировка каждые 15 с, возраст FBU-сообщений 10–20 с). `DemoServerProtocol/DemoServerConnection` — рукопожатие на relay и на клиента. `DemoClient` — показ на целевых ПК (окно/фулскрин).
- **Auth**: demo-клиенты аутентифицируются на relay по **Token** (RFB security type 40); токен — `CryptoCore::generateChallenge()` в аргументах фичи (`demoAccessToken`).
- Конфиг `[Demo]`: `SlowDownThumbnailUpdates`, `BandwidthLimit` (100), `FramebufferUpdateInterval` (50), `KeyFrameInterval` (10), `MemoryLimit` (128 МБ).

**RemoteAccess** (`plugins/remoteaccess`) • UID `387a0c43-…`. Удалённый просмотр/управление.
- Фичи: `RemoteView` (Session|Master), `RemoteControl` (Session|Master), `ClipboardExchange` (Meta).
- Открывает **VNC-клиент (`VncView`)** к цели поверх Veyon-аутентифицированного RFB; `remoteAccess(hostAddress, viewOnly)`. **Обмен буфером** — `FeatureMessage` с версией и PNG-изображением (`clipboardImageFormat()=="PNG"`), защищён версиями + `QMutex`; можно глобально отключить (`clipboardSynchronizationDisabled()`). Серверный компонент подписан на `QGuiApplication::clipboard()->dataChanged`.
- CLI-модуль `remoteaccess`: `view`, `control`.

**ScreenLock** (`plugins/screenlock`) • UID `2ad98ccb-…`.
- Фичи: `ScreenLock` (Mode) — блокирует ввод + затемняет экран (`LockWidget`); `InputDevicesLock` (Mode|Meta) — только ввод. При старте Service повторно включает устройства ввода (восстановление после сбоя). Использует `PlatformInputDeviceFunctions`, `setSystemUiState`, `disableScreenSaver`.

**PowerControl** (`plugins/powercontrol`) • UID `4122e8ca-…`.
- Фичи: `PowerOn` (**Wake-on-LAN** — `QUdpSocket`, UDP broadcast, порт 9, `QtConcurrent`; CLI `powercontrol on`), `Reboot`, `PowerDown` + под-фичи `PowerDownNow`, `InstallUpdatesAndPowerDown`, `PowerDownConfirmed`, `PowerDownDelayed`.
- Reboot/PowerDown — `FeatureMessage` серверу → `PlatformCoreFunctions::reboot()`/`powerDown(installUpdates)`.

**TextMessage** (`plugins/textmessage`) • UID `8ae6668b-…`.
- Фича `TextMessage` (Action|AllComponents). Единственная команда `ShowTextMessage`, payload `Text/Icon/Title`; контент санитизируется `TextMessageSanitizer` (`QTextDocumentFragment`). Master — диалог, worker сессии — показ.

**UserSessionControl** (`plugins/usersessioncontrol`) • UID `80580500-…`.
- Фичи `UserLogin`/`UserLogoff` (Action|Master|Service). Master шлёт `Username/Password`; сервер (Service) выполняет вход/выход (`prepareLogon`/`performLogon`/`logoff`). `Password` — **чувствительный** аргумент (`sensitiveArguments()`), исключается из логов.

**Screenshot** (`plugins/screenshot`) • UID `ee322521-…`.
- Фича `Screenshot` (Action|Master) — снимает уже полученный удалённый framebuffer как изображение; в CLI/WebAPI ждёт до `FramebufferWaitTimeout=10000` мс кадра. Целиком на master (локальная запись файла).

**DesktopServices** (`plugins/desktopservices`) • UID `a54ee018-…`.
- Фичи `StartApp` / `OpenWebsite` (Action|AllComponents) + динамические под-фичи из predefined-приложений/сайтов. Master — диалоги/валидация; worker неуправляемой сессии — `runApplicationAsUser()` / `openWebsite()` (URL-handler). Конфиг `[DesktopServices]`: `PredefinedApplications`, `PredefinedWebsites` (Legacy `PredefinedPrograms`).

**FileTransfer** (`plugins/filetransfer`) • UID `d4bb9c42-…`.
- Фичи `DistributeFiles` (рассылка) и `FileCollect` (сбор). Протокол `FeatureCommand {StartFileTransfer, ContinueFileTransfer, CancelFileTransfer, FinishFileTransfer, OpenTransferFolder, StopWorker, InitFileCollection, FinishFileCollection, RetryFileTransfer, SkipFileTransfer}` с `Argument` (`TransferId`, `FileName`, `DataChunk`, `Files`, …). Передача по `TransferId` (QUuid) порциями `DataChunk` через `FeatureMessage`; запись — в worker сессии пользователя; обработка занятых файлов (`LockedFileAction`). Конфиг `[FileTransfer]`: каталоги (`%HOME%`, `%DOCUMENTS%`), `CollectFilesRecursively`, `FilesToExcludeFromCollecting` (`*.lnk;*.desktop`), режимы группировки (в т.ч. исходное написание `CollectedFilesGroupingAttibute1..3`).

### 7.3. Каталоги и группы

**BuiltinDirectory** (`plugins/builtindirectory`) • UID `14bacaaa-…` (`ProvidesDefaultImplementation`). Локальный каталог «локации → компьютеры» (`Location`/`Computer`/`Root`), реализует `NetworkObjectDirectory`. CLI-модуль `networkobjects`: `add/remove/clear/dump/list/import/export/help`. Конфиг `[BuiltinDirectory] NetworkObjects` (+legacy `[LocalData]`).

**LDAP/AD** (`plugins/ldap`) • UID `6f0a491e-…` (SPDX **LGPL-2.0-or-later**). Реализует `NetworkObjectDirectoryPluginInterface` (`LdapDirectory`) и `UserGroupsBackendInterface`; транспорт LDAP/LDAPS через `kldap-light`. CLI `ldap`: `autoconfigurebasedn`, `query`. Конфиг `[LDAP]`: `ServerHost`, `ServerPort` (389), `ConnectionSecurity` (none/STARTTLS/LDAPS), `TLSVerifyMode`, `TLSCACertificateFile`, `BindDN`, `BindPassword` (**зашифрован**, `Configuration::Password`; апгрейд перешифровывает открытый пароль при длине < 64), деревья пользователей/групп/компьютеров, атрибуты-маппинги, фильтры, `MapContainerStructureToLocations` и др.

**SystemUserGroups** (`plugins/systemusergroups`) • UID `2917cdeb-…` (`ProvidesDefaultImplementation`). Бэкенд `UserGroupsBackendInterface` для локальных/доменных групп ОС (делегирует платформенным user-функциям).

### 7.4. Управление ключами

**AuthKeys** (`plugins/authkeys`) • UID `4790bad8-…`. CLI-модуль `authkeys`: `create/delete/list/import/export/extract/setaccessgroup`. Управляет парами **публичный/приватный** ключей для KeyFile-аутентификации (`RfbVeyonAuth::KeyFile=3`); `extract` извлекает публичный из приватного (перенос на вторичный master), `setaccessgroup` ограничивает права чтения файла ключа группой; проверки прав/читаемости ключей.

**Testing** (`plugins/testing`) • UID `a8a84654-…`. Диагностический CLI-модуль `testing`: `checkaccess`, `authorizedgroups`, `accesscontrolrules`, `isaccessdeniedbylocalstate`, `ping`.

### 7.5. Платформенные плагины

**Windows** (`plugins/platform/windows`) • UID `1baa01e0-…` (`ProvidesDefaultImplementation`). Реализует `PlatformPluginInterface` (7 наборов функций): `Core` (reboot/powerDown/event log/StandardInput), `Filesystem`, `InputDevice` (драйвер **Interception**, `SendSAS`, кастомная схема питания), `Network` (ping IPv4/IPv6, firewall exception, keepalive), `Service` (SCM), `Session` (WTS), `User`. Ключевые классы: `WindowsServiceCore`, `WindowsServiceControl`, `WtsSessionManager`, `DesktopInputController`, `SasEventListener`, `WindowsKeyboardShortcutTrapper`, `XEventLog`/`CXEventLog`. Встраивает исходники UltraVNC (`vnckeymap.cpp`, `authSSP.cpp`, `GenClientServerContext.cpp`), требует `Qt6 GuiPrivate`. Конфиг `[Windows]`: `SoftwareSASEnabled`, `InterferingWindowsHandling`, `DisableSSPIBasedUserAuthentication`, `HideDesktop/Taskbar/StartMenuForScreenLock`, `UseCustomPowerSchemeForScreenLock`, `UseInterceptionDriver`, `DisableTouch/Keyboard/MouseDevicesForScreenLock`, `LogonInputStartDelay`, `LogonKeyPressInterval`.

**Linux** (`plugins/platform/linux`) • UID `63928a8a-…` (`ProvidesDefaultImplementation`). Наборы: `Core` (D-Bus менеджеры KDE/GNOME/MATE/XFCE/systemd-logind/ConsoleKit, ингибирование скринсейвера Wayland, libproc2), `Filesystem`, `InputDevice` (X11 — обнуление keymap; Wayland — `InputBlockHelper`), `Network`, `Service` (systemd/`systemctl`/D-Bus, `LinuxServerProcess`, `LinuxServiceCore`, `LinuxServiceBusInterface`), `Session` (logind D-Bus: `State/Class/Type/DesktopEnvironment`), `User` (PAM через `LogonHelper`+auth-helper). Подпроекты `auth-helper/` и `input-helper/`; `AuthenticationLimiter`; `LinuxSessionEnvironment`. Конфиг `[Linux]`: `PamServiceName`, `MinimumUserSessionLifetime`, `UserLoginKeySequence`, `UserLoginInputStartDelay`, `UserLoginTextInputKeyPressInterval`, `UserLoginControlKeyPressInterval`.

### 7.6. VNC-бэкенды (`plugins/vncserver`)

Родительский CMake собирает один из пяти бэкендов (`VncServerPluginInterface`); **Veyon Server** отдаёт этот RFB-эндпоинт, клиенты аутентифицируются security type 40.

| Бэкенд | Plugin UID | Назначение | Особенности |
|---|---|---|---|
| **external** | `67dfc1c1-…` | Делегирует внешнему VNC-серверу | порт **5900**, пароль зашифрован (`[ExternalVncServer]`), `runServer` крутит event loop |
| **headless** | `f626f759-…` | Синтетический буфер (встроенный LibVNCServer) | 640×480, `[HeadlessVncServer] BackgroundColor` |
| **ultravnc-builtin** (Win) | `39d7a07f-…` | Встроенный **UltraVNC** | loopback-only, Desktop Duplication, `[UltraVNC]` `CaptureLayeredWindows/MultiMonitorSupport/DeskDupEngine/MaxCPU` и др. |
| **x11vnc-builtin** (Linux/X11) | `39d7a07f-…` (общий) | Встроенный **x11vnc** | `-localhost -nosel -nosetclipboard`, XShm, `[X11Vnc] XDamageDisabled/ExtraArguments` |
| **pipewire** (Linux/Wayland) | `3b8e5c1a-…` | Захват через **XDG Desktop Portal RemoteDesktop** + PipeWire | `PortalSession` (CreateSession→SelectDevices→SelectSources→Start→OpenPipeWireRemote), `PipeWireFramebuffer` (PipeWire в отдельном потоке → rfbScreen), ввод через `Notify*`, `PortalInputDispatcher` (коалесцирование движения, гарантированный Release), id `io.veyon.veyon-server`, `[PipeWireVnc] PersistRestoreToken` |

### 7.7. WebAPI (`plugins/webapi`) • UID `e11bee03-…`
Собирается при `WITH_WEBAPI`. HTTP/JSON **REST под `/api/v1/`**, работает внутри **Veyon Service** как Veyon-master к цели (по умолчанию localhost).
- Маршруты: `GET authentication/`, `POST/DELETE authentication/<host>`, `GET framebuffer` (params `format/compression/quality/width/height`), `GET feature`, `GET/PUT feature/<uid>` (`{active, arguments}`), `GET user`, `GET session`, `GET hoststate/<arg>`, debug-only `GET debug/info|sleep/<arg>`.
- **Аутентификация**: UUID методов key file `0c69b301-…`, logon `63611f7c-…`, dummy `0f4e6525-…`; при успехе выдаётся **connection UUID**, дальше — заголовок `Connection-Uid`. `WebApiAuthenticationProxy` сводит HTTP-auth к реальному Veyon RFB-auth (KeyFile/Logon), блокируя worker-поток на `QWaitCondition`.
- Framebuffer кодируется `QImageWriter` в `QtConcurrent` (PNG/JPEG и др., present-complete-updates).
- Конфиг `[WebAPI]`: `HttpServerEnabled` (false), `HttpServerPort` (**11080**), `ConnectionLifetime` (3 ч), `ConnectionIdleTimeout` (60 с), `ConnectionAuthenticationTimeout` (15 с), `ConnectionLimit` (32), `HttpsEnabled` (false), `TlsCertificateFile`, `TlsPrivateKeyFile`.
- **Безопасность**: опциональный TLS (OpenSSL/`QSslServer`), `WebApiLogRedaction` (скрытие credentials/токенов, заголовки `Connection-Uid/Authorization/Cookie/…`), **блокировка привилегированных фич** `DistributeFiles`/`FileCollect`/`Screenshot` (master-часть оперирует локальными файлами от root/SYSTEM), лимиты и таймауты. Встроенный Python-клиент (`python/veyon/__init__.py`) с хелперами (`lock_screen`, `powerdown_computer`, `start_demo_server`, …).

### 7.8. Справочник UID плагинов
| Каталог | Имя | Plugin UID |
|---|---|---|
| authkeys | AuthKeys | `4790bad8-4c56-40d5-8361-099a68f0c24b` |
| builtindirectory | BuiltinDirectory | `14bacaaa-ebe5-449c-b881-5b382f952571` |
| demo | Demo | `1b08265b-348f-4978-acaa-45d4f6b90bd9` |
| desktopservices | DesktopServices | `a54ee018-42bf-4569-90c7-0d8470125ccf` |
| filetransfer | FileTransfer | `d4bb9c42-9eef-4ecb-8dd5-dfd84b355481` |
| ldap | LDAP/AD | `6f0a491e-c1c6-4338-8244-f823b0bf8670` |
| platform/windows | WindowsPlatformPlugin | `1baa01e0-02d6-4494-a766-788f5b225991` |
| platform/linux | LinuxPlatformPlugin | `63928a8a-4c51-4bfd-888e-9e13c6f3907a` |
| powercontrol | PowerControl | `4122e8ca-b617-4e36-b851-8e050ed2d82e` |
| remoteaccess | RemoteAccess | `387a0c43-1355-4ff6-9e1f-d098e9ce5127` |
| screenlock | ScreenLock | `2ad98ccb-e9a5-43ef-8c4c-876ac5efbcb1` |
| screenshot | Screenshot | `ee322521-f4fb-482d-b082-82a79003afa7` |
| systemusergroups | SystemUserGroups | `2917cdeb-ac13-4099-8715-20368254a367` |
| testing | Testing | `a8a84654-40ca-4731-811e-7e05997ed081` |
| textmessage | TextMessage | `8ae6668b-9c12-4b29-9bfc-ff89f6604164` |
| usersessioncontrol | UserSessionControl | `80580500-2e59-4297-9e35-e53959b028cd` |
| vncserver/external | ExternalVncServer | `67dfc1c1-8f37-4539-a298-16e74e34fd8b` |
| vncserver/headless | HeadlessVncServer | `f626f759-7691-45c0-bd4a-37171d98d219` |
| vncserver/ultravnc-builtin | BuiltinUltraVncServer | `39d7a07f-94db-4912-aa1a-c4df8aee3879` |
| vncserver/x11vnc-builtin | BuiltinX11VncServer | `39d7a07f-…` (общий) |
| vncserver/pipewire | PipeWireVncServer | `3b8e5c1a-9f72-4d3e-b6a0-2c7f1e8d4b95` |
| webapi | WebAPI | `e11bee03-b99c-465c-bf90-7e5339b83f6b` |

---

## 8. Master-приложение (`master`)

GUI преподавателя: сетка мониторинга, панели, тулбар фич, управление подключениями к машинам учеников. Сборка — `build_veyon_application(veyon-master NAME Master …)`, ресурсы `resources/master.qrc` (+`examples.qrc` в debug).

### 8.1. Точка входа (`master/src/main.cpp`)
1. `VeyonCore::setupApplicationParameters()`; `QApplication app;` (`lastWindowClosed→quit`).
2. `VeyonCore core(&app, Component::Master, "Master")`.
3. Debug: при `VEYON_MASTER_CREATE_DOC_FIGURES` — `DocumentationFigureCreator().run()` (генерация иллюстраций документации) и выход.
4. `QSplashScreen splash(":/master/splash.png")`.
5. `MainWindow::initAuthentication()` и `initAccessControl()` (последняя проверяет, если `accessControlForMasterEnabled()`, право текущего пользователя на доступ к `127.0.0.1`).
6. `VeyonMaster masterCore(&core)` → строит `MainWindow`.
7. splash.finish, show, `core.exec()`.

### 8.2. `VeyonMaster` — объект приложения
Наследник `VeyonMasterInterface` (контракт для фич: `mainWindow`, `userConfigurationObject`, `localSessionControlInterface`, `all/selected/filteredComputerControlInterfaces`, `reloadSubFeatures`). Владеет:
- `UserConfig` (store `"VeyonMaster"`), `ComputerManager`, `ComputerControlListModel`, `ComputerMonitoringModel`, `localSessionControlInterface` (к своей машине `localhost:11100+sid`, `UpdateMode::Disabled`), `MainWindow`, `m_currentMode`.
- **`featureList()`** — собирает master-фичи: плагины в стабильном порядке, фичи с `Flag::Master`, не `Meta`, без `parentUid`, не в `disabledFeatures()`; сначала режимы, затем действия.
- **`subFeatures(parent)`** — под-фичи того же плагина с `parentUid==parent`.
- **`runFeature(feature)`** (тулбар): берёт `filteredComputerControlInterfaces()` (видимые в сетке); если режим — `stopAllFeatures()` и либо возврат в мониторинг (если уже текущий/под-фича), либо старт режима с `m_currentMode`; иначе `featureManager().startFeature(...)`.
- **`enforceDesignatedMode()`** — принудительные режимы, назначенные сервером.
- **`shutdown()`** — стоп всех фич и ожидание (до 60 с) опустошения очередей сообщений (graceful teardown, чтобы «stop» дошёл до клиентов).

### 8.3. `MainWindow` и `MainToolBar`
- `MainWindow` (`QMainWindow`): восстанавливает геометрию/состояние из `UserConfig`; собирает статус-бар (кнопки панелей, фильтр, переключатели «включённые»/«с залогиненными», слайдер размера, авто-размер, кастомные позиции, «выровнять», «о программе»); **три вложенных сплиттера**: `MainSplitter` (ComputerSelectPanel + ScreenshotManagementPanel + monitoringSplitter), `MonitoringSplitter` (slideshow/spotlight + сетка), `SlideshowSpotlightSplitter`. Панели скрываемы (кнопки статус-бара). Тулбар (`MainToolBar`) строится из `addFeaturesToToolBar()` (кнопки фич; режимы — checkable в `QButtonGroup`, под-фичи — в `QMenu` через `addSubFeaturesToToolButton`). `closeEvent` блокирует закрытие при активном не-мониторинговом режиме и сохраняет сплиттеры; **F5** — обновить каталог, **F11** — fullscreen.
- `MainToolBar`: расширяемый тулбар (боксовый layout вместо chevron), опции «только иконки»/«без подсказок» (в `UserConfig`).

### 8.4. Подключения и мониторинг
- **`ComputerManager`** — конвейер моделей дерева: `NetworkObjectTreeModel → NetworkObjectOverlayDataModel (добавляет колонки User/Logged in since) → NetworkObjectFilterProxyModel (группы/исключения) → CheckableItemProxyModel (tri-state по UID)`. `selectedComputers()` рекурсивно собирает `Computer` из отмеченных Host-узлов. Экспорт списка в CSV, overlay-обновления пользователя/аптайма.
- **`ComputerControlListModel`** — мост «выбранные компьютеры → живые `ComputerControlInterface`»: `reload()`/`update()` (diff), `startComputerControlInterface()` вешает сигналы (framebuffer → repaint, state → иконка, user/session/features → tooltip/overlay), `updateComputerScreenSize()` задаёт `setScaledFramebufferSize` (сервер шлёт предмасштабированные кадры).
- **`ComputerMonitoringModel`** — прокси с фильтрами по состоянию (`StateRole`), непустому логину и regex-поиску.
- **`ComputerMonitoringWidget`** (QListView IconMode + миксин `ComputerMonitoringView`) — сетка миниатюр: контекстное меню фич, двойной клик (настраиваемая фича), **press-and-hold** → `ComputerZoomWidget` (полноэкранный live-просмотр), Ctrl+колесо — размер, авто-подбор размера иконок.
- **`ComputerMonitoringView`** (mixin) — общие фильтры, размер, авто-размер, второй путь `runFeature()` (контекстное меню/slideshow/spotlight).
- **`ComputerItemDelegate`** — рисует миниатюру + «пилюлю» активных фич; **`FlexibleListView`** — свободная сетка позиций, сохраняемая по UID.
- **`ComputerZoomWidget`** — полноэкранный `VncViewWidget` одного ПК (мультимонитор Tab/Backtab).

### 8.5. Панели и модели каталога
- **Slideshow** (`SlideshowModel` показывает по одному ПК по таймеру; `SlideshowPanel` — свой `ComputerMonitoringWidget`, duration 1–10 с, отдельное окно).
- **Spotlight** (`SpotlightModel` — набор закреплённых интерфейсов; `setUpdateInRealtime` переключает `UpdateMode::Live/Monitoring`; `SpotlightPanel` — средний клик для добавления/удаления).
- **`ScreenshotManagementPanel`** — просмотр/удаление PNG из `screenshotDirectory()` (слежение `QFileSystemWatcher` + дебаунс).
- **`ComputerSelectPanel`** — дерево локаций/компьютеров с поиском, добавлением локации (`LocationDialog`), сохранением списка (CSV).
- Модели каталога: `NetworkObjectTreeModel` (ленивый адаптер над `NetworkObjectDirectory`), `NetworkObjectOverlayDataModel` (доп. колонки), `NetworkObjectFilterProxyModel` (фильтры локаций/исключений), `CheckableItemProxyModel` (tri-state по UID, сохранение состояний), `KExtraColumnsProxyModel` (вендоренный KDAB, LGPL).
- **`UserConfig`** — per-user настройки (JsonStore, User): checked-объекты, позиции, размер/авто-размер, фильтры, длительность слайдшоу, spotlight-realtime, splitter-состояния, геометрия, режим тулбара; поддержка шаблона `VeyonMaster.json` в `configurationTemplatesDirectory()`.

### 8.6. Сквозной путь выполнения фичи
- **Тулбар**: `ToolButton.clicked → VeyonMaster::runFeature(feature)` → для режима стоп конфликтующих + старт; иначе `FeatureManager::startFeature(*this, feature, interfaces)`.
- **Контекст/двойной клик/slideshow/spotlight**: `ComputerMonitoringView::runFeature(feature)` (по выбранным, иначе по видимым) → `FeatureManager::startFeature`.
- `FeatureManager::startFeature` обходит все `FeatureProviderInterface`-плагины; для режима проставляет `setDesignatedModeFeature(uid)` на интерфейсах.
- Далее плагин шлёт `FeatureMessage` через `ComputerControlInterface::sendFeatureMessage` → `VeyonConnection` → **Veyon Server** → **worker**. Обратные сообщения (`handleFeatureMessage`) обновляют activeFeatures/designatedMode/framebuffer/user → иконки на миниатюрах, tooltip, overlay, состояние кнопок.
- **Стоп**: `stopAllFeatures`/`shutdown` → `FeatureManager::stopFeature` → дренаж очередей.

---

## 9. Воркеры (`worker`)

`veyon-worker` — изолированный процесс на одну «фичу»; нужен для операций, требующих пользовательского контекста (запуск программ, файлы, текст, блокировка) и для снижения риска в привилегированном сервере.

### 9.1. Файлы и работа
- `worker/src/`: `main.cpp`, `VeyonWorker.{h,cpp}`, `FeatureWorkerManagerConnection.{h,cpp}`, `VeyonWorkerInterface.h`.
- **`VeyonWorker`**: создаёт `VeyonCore(..., Component::Worker, "FeatureWorker-<uuid>")`; ищет фичу по `featureUid`, проверяет, что она не в `disabledFeatures()` (иначе `qFatal`); запускает обработку сообщений фичи.
- **`FeatureWorkerManagerConnection`**: TCP к `featureWorkerManagerPort()+sessionId` (**11300+sid**), по подключению шлёт init-сообщение с `featureUid`; при разрыве связи — `QCoreApplication::exit(0)` (воркер не живёт без менеджера). Таймер повторного подключения.
- **Жизненный цикл**: `veyon-server` (`FeatureWorkerManager`) порождает воркер под фичу при первом обращении; воркер обслуживает `handleFeatureMessage(...)`, исполняет операцию в контексте нужной сессии (для user-фич — в неуправляемой пользовательской сессии через платформенные функции), завершается по команде/разрыву.

### 9.2. IPC «менеджер ↔ воркер» и безопасность
- `FeatureWorkerManager` (`core`) слушает `127.0.0.1:11300+sessionId`; структура `Worker` хранит `QPointer<QTcpSocket>`, `QPointer<QProcess>`, очередь `pendingMessages`, **токен** (`CryptoCore::generateChallenge().toBase64()`) и флаг `authenticated`.
- **Два способа запуска**: *managed system worker* — `QProcess::start(workerFilePath, {featureUid})` с токеном в **stdin** (системные фичи); *unmanaged session worker* — `platform().coreFunctions().runProgramAsUser(workerFilePath, {featureUid}, user, desktop, token+'\n')` от имени пользователя сессии (фичи, нужные на рабочем столе пользователя, напр. `DesktopAccessDialog`).
- Воркер читает токен из **stdin** (`StandardInputReader`) → `FeatureWorkerManagerConnection::setAuthToken()`; при подключении шлёт `FeatureMessage(featureUid, Command::Init, {AuthToken: token})` **plain-кадрированием** (`VariantArrayMessage` без RFB-байта-типа, в отличие от серверного канала).
- Менеджер сверяет токен; при совпадении — `authenticated=true` и отправка накопленных сообщений. Защиты: таймаут аутентификации 30 с (и процесса, и сокета), удаление stale-воркера, перезапуск упавшего (`terminate`→`kill`), лимит очереди 256, `MessageArgument::AuthToken`.

---

## 10. CLI (`cli`)

`veyon-cli` — утилита командной строки для настройки, управления службой, запуска фич и интерактивного shell. Построена на плагинной архитектуре команд (`CommandLinePluginInterface`).

### 10.1. Точка входа и диспетчеризация (`cli/src/main.cpp`)
- На Linux: `QCoreApplication`, если не задан `DISPLAY`, иначе `QApplication` (для фич, способных открывать окна); на прочих ОС — `QApplication`.
- Спец-аргументы: `-v`/`--version`, `about` (версии Veyon/Qt/OpenSSL через `SSLeay_version`). Если уровень логов не задан — выставляет `VEYON_LOG_LEVEL=Nothing` (чистый вывод).
- `VeyonCore core(&app, Component::CLI, "CLI")`.
- Регистрирует «встроенные» модули как `registerExtraPluginInterface`: `ConfigCommands`, `FeatureCommands`, `PluginCommands`, `ServiceControlCommands`, `ShellCommands`.
- Собирает все плагины с `CommandLinePluginInterface`; **модуль = `argv[1]`**. Команда = `argv[2]` → ищется слот `handle_<command>(QStringList)` через `QMetaObject::invokeMethod`; результат — `RunResult` (Successful→0 с `[OK]`, Failed→-1 с `[FAIL]`, и т.п.). Без команды — `handle_main()` (интерактивный режим) либо подсказка по модулям/командам.

### 10.2. Модули и команды
| Модуль | Класс | Команды | Назначение |
|---|---|---|---|
| `config` | `ConfigCommands` | `clear, list, import, export, get, set, unset, upgrade` | системная конфигурация |
| `feature` | `FeatureCommands` | `list, show, start, stop, help` | управление фичами на хосте |
| `plugin` | `PluginCommands` | `list, show` | список/таблица плагинов |
| `service` | `ServiceControlCommands` | `register, unregister, start, stop, restart, status` | управление службой |
| `shell` | `ShellCommands` | `handle_main, run` | REPL и запуск скриптов |

- **config**: `clear` — очистка `LocalStore(System)`; `list [defaults|types]` — перебор всех свойств (кроме Legacy), вывод `key=value` (значение/default/`[type]`); `import <file>` — мерж из `JsonStore`; `export <file>` — выгрузка; `get <key[/parentKey]>`; `set <key> <value> [type]` — с авто-определением типа, шифрованием паролей (`key` содержит `password`/`type==password` → `cryptoCore().encryptPassword`), списки через `;`, JSON для array; `unset`; `upgrade`. После изменений — `applyConfiguration()` (автозапуск службы, исключения брандмауэра для `veyon-server`/`veyon-worker`, платформенные настройки).
- **feature**: `list` — имена фич; `show` — таблица (Name/Description/Master/Service/Worker/UID/Plugin); `start|stop <HOST> <FEATURE> [json]` — единственная сетевая команда CLI: `initAuthentication()`, `ComputerControlInterface::create(host)` + `start()`, ожидание `State::Connected` (30 с через `QEventLoop`), `featureManager.controlFeature(uid, Start|Stop, args, {iface})`, ожидание опустошения очереди (10 с).
- **plugin**: `list`, `show` (Name/Description/Version/UID).
- **service**: `register/unregister/start/stop/restart/status` через `VeyonServiceControl` → `PlatformServiceFunctions`.
- **shell**: `handle_main()` — REPL с приглашением `VEYON> `; `run <file>` — построчный запуск; каждая команда исполняется новым процессом `veyon-cli` (`QProcess::execute(applicationFilePath(), splitCommand(...))`).
- Man-страница `cli/veyon-cli.1`.

---

## 11. Configurator (`configurator`)

GUI-настройка конфигурации Veyon; работает с тем же `VeyonConfiguration`.

### 11.1. Точка входа и повышение прав (`configurator/src/main.cpp`)
- `VeyonCore core(&app, Component::Configurator, "Configurator")`.
- **Elevation**: если не задано `VEYON_CONFIGURATOR_NO_ELEVATION`, процесс не админ и нет лишних аргументов → `platform().coreFunctions().runProgramAsAdmin(appFilePath, {"-elevated"})` (иначе — предупреждение и работа с обычными правами).
- Проверка `VeyonConfiguration().isStoreWritable()` (иначе критическая ошибка, выход -1). Создаёт `MainWindow`.

### 11.2. `MainWindow`
- `loadConfigurationPagePlugins()`: отбирает плагины с `ConfigurationPagePluginInterface`, `createConfigurationPage()` → страницы в `QStackedWidget` (`ui->configPages`) + элементы `ui->pageSelector`. Встроенные страницы (General/Service/Master/AccessControl) — из `MainWindow.ui`.
- `reset(bool onlyUI)`: `config().clear(); reloadFromStore();` затем `page->resetWidgets()` (каждая страница заполняет виджеты из `config()`); `apply`-кнопка выключается. В конструкторе — `reset(true)`; при расхождении локальных/полных данных — сразу `configurationChanged()`.
- Изменения: `UiMapping` пишет значения обратно в `VeyonConfiguration` → сигнал `configurationChanged` → включение Apply (`m_configChanged=true`).
- **`apply()`**: `ConfigurationManager` → `saveConfiguration()` (`LocalStore(System).flush`) + `applyConfiguration()` (автозапуск службы, исключения брандмауэра для server/worker, платформенные настройки); затем `page->applyConfiguration()`. Ошибка записи → `QMessageBox::critical`.
- **`resetConfiguration()`**: подтверждение → `clearConfiguration()` + `reset(false)`.
- Ctrl+S → Apply; `loadSettingsFromFile()`/`saveSettingsToFile()` — импорт/экспорт JSON-файла настроек (`JsonStore`).
- **View mode** Standard/Advanced (`QActionGroup`): Standard скрывает виджеты/страницы с флагом свойства `Advanced`/`Hidden`. `closeEvent` спрашивает при несохранённых изменениях.

### 11.3. Механизм связывания конфигурации (`UiMapping`)
- Конфигурация — дерево `Configuration::Object` из `Configuration::TypedProperty<T>` (ключ, parentKey, default, flags), описанных макросами `FOREACH_VEYON_*_CONFIG_PROPERTY` в `VeyonConfigurationProperties.h`.
- `INIT_WIDGET_FROM_PROPERTY(...)` и `CONNECT_WIDGET_TO_PROPERTY(...)` (в `Configuration/UiMapping.h`) связывают виджеты (`QCheckBox/QComboBox/QLineEdit/QSpinBox/…` и enum-классы) со свойствами. `ConfigurationPage` (`resetWidgets`/`connectWidgetsToProperties`/`applyConfiguration`/сигнал `widgetsChanged`) реализует это по группам.
- **Хранилище** — `Configuration::LocalStore` (`QSettings`): Windows `Registry64Format`, иначе `NativeFormat`; области System/User; JSON-значения как `@JsonValue(<base64>)`, enum — int. `Configuration::JsonStore` — файловый JSON-бэкенд (Configurator/CLI).

### 11.4. Страницы конфигурации
- **General**: языки переводов (`veyon*.qm`), бэкенды групп пользователей (`UserGroupsBackendManager`), каталоги network objects; **тест аутентификации** (`initAuthentication()` + для Logon `platform().userFunctions().authenticate(...)`); открытие каталога логов, очистка лог-файлов (с остановкой/перезапуском службы).
- **Service**: состояние службы (обновление раз в 2 с через `VeyonServiceControl`), выбор **VNC-сервер-плагина** (комбо из `VncServerPluginInterface`) + встраивание его конфигурационного виджета; группы `SERVICE` (порты/активная сессия/multi-session/лимит соединений/автозапуск/уведомления/скрытие трея/session-metadata) и `NETWORK` (`VeyonServerPort`, `VncServerPort`, `FeatureWorkerManagerPort`, `DemoServerPort`, `FirewallExceptionEnabled`, `LocalConnectOnly`). После Apply — предложение перезапустить службу.
- **Master**: каталоги (user config/скриншоты/шаблоны), `computerDoubleClickFeature` (фичи `Flag::Master` без `Meta`), включение/выключение фич (попадают в `disabledFeatures` → воркер не запустит), guest-user настройки.
- **AccessControl**: модель правил (`AccessControlRuleListModel`, иконки по действию), диалог редактирования правила (`AccessControlRuleEditDialog`: субъекты AccessingUser/AccessingComputer/LocalUser/LocalComputer; условия MemberOfUserGroup, GroupsInCommon, LocatedAt, SameLocation, AccessFromLocalHost, AccessFromLocalUser, AccessFromAlreadyConnectedUser, NoUserLoggedOn, ComputerAlreadyBeingAccessed; действие None/Allow/Deny/AskForPermission; ignore/invert conditions), порядок правил = приоритет (вверх/вниз); тест групп (`processAuthorizedGroups`) и тест правил (`AccessControlRulesTestDialog` → `processAccessControlRules(...)`); управление авторизованными группами (с очисткой недоступных бэкенду).

### 11.5. Логика правил доступа (`AccessControlProvider`)
- Если `isAccessRestrictedToUserGroups` — пересечение групп пользователя с `authorizedUserGroups` → Allow/Deny (`UserNotInAuthorizedUserGroups`).
- Иначе если `isAccessControlRulesProcessingEnabled` — правила по порядку: `Action::None` пропуск; `matchConditions()` (условия по «И», `areConditionsInverted()` инвертирует; regex `/.../` и wildcard `*`, иначе точное совпадение) → первое совпавшее: `Allow`, `AskForPermission` (`ToBeConfirmed`), иначе `Deny`.
- Иначе (ничего не настроено) → `Allow`. `isAccessToLocalComputerDenied()` ограничивает bind прокси только loopback. `sendDetails(...)` — отправка деталей отказа клиенту (RFB-фича 41).

---

## 12. Сеть, порты, протоколы, безопасность (сводно)

### 12.1. Порты по умолчанию
| Назначение | Порт | Формула |
|---|---|---|
| Veyon-сервер (RFB-прокси, вход master) | **11100** | `veyonServerPort()` |
| Внутренний VNC-сервер (локальный) | **11200** | `vncServerPort()(+sessionId)` |
| Менеджер фича-воркеров (localhost) | **11300** | `featureWorkerManagerPort()+sessionId` |
| Демо-сервер (ретранслятор экрана) | **11400** | `demoServerPort()` |

Все значения настраиваемы; к базовым портам прибавляется `sessionId` для мультисессионности.

### 12.2. Протокол
- **RFB (VNC)** — базовый транспорт (обновления кадров, события ввода).
- Расширение Veyon: тип безопасности **40** (`rfbSecTypeVeyon`) при рукопожатии; собственный тип сообщения **41** для `FeatureMessage` (команды фич).
- Сообщения фич: `featureUid + command + QVariantMap`, упаковка `VariantArrayMessage` (big-endian, лимиты).

### 12.3. Безопасность
- **Аутентификация**: RSA-4096; KeyFile-подпись challenge (EMSA3-SHA512), Logon-пароль (OAEP), Token.
- **Контроль доступа**: правила по пользователям/группам/IP; проверка на серверной стороне (`ServerAccessControlManager`) и опционально для master.
- **Риски/ограничения**: базовая поставка работает поверх «голого» RFB-канала **без TLS** (шифруется только момент передачи учётных данных RSA; далее трафик не шифруется). Комментарий в `CMakeLists.txt` про «its own TLS to masters» вводит в заблуждение — шифрования канала нет, есть только RSA-аутентификация. WebAPI-плагин может поднимать HTTPS (`qthttpserver` + TLS-харнесс в тестах).
- **Защита от вредоносных данных**: строгая валидация `VariantStream`, лимиты размеров, `Filesystem::safeJoin`, санитизация окружения сессий (Linux allow-list переменных), проверка build-version плагинов.

---

## 13. Сборка, CI, упаковка, тесты

- **Сборка**: CMake-суперпроект; компоненты включаются опциями; `BuildVeyonPlugin.cmake` собирает плагины как `MODULE`, проверяет build-version.
- **CI**: GitHub Actions (матрица RHEL 8 / Fedora 44 и др.), сборка пакетов; Nix `flake.nix`.
- **Упаковка Windows**: NSIS (`nsis/veyon.nsi.in`), иконки/`.desktop` для Linux через `xdg_install`.
- **Тесты** (`tests/`): unit-тесты Qt Test + **libFuzzer**-харнессы (`variantstream`, `variantarraymessage`, `vncclientprotocol`, `vncserverprotocol`, `textmessagesanitizer`), TLS-харнесс для WebAPI. Это подтверждает фокус на безопасность разбора сетевых данных.

---

## 14. Итоговые наблюдения

1. **Зрелая модульная архитектура**: чёткое разделение core / server / service / worker / master / cli / configurator, единый `VeyonCore`-синглтон, плагинная расширяемость с контролем ABI.
2. **Своя реализация RFB-стека** (клиент и сервер) вместо готового — ради контроля над масштабированием кадров, качеством и встраивания «фича»-сообщений; при этом `libvncserver`/`ultravnc`/`x11vnc` используются как серверные движки захвата/инъекции.
3. **Безопасность**: сильная асимметричная аутентификация (RSA-4096), но транспорт не шифруется — для защищённых сетей нужен внешний VPN/туннель.
4. **Мультисессионность** через `sessionId`-смещение портов и per-session `veyon-server`, управляемый службой ОС (WTS на Windows, logind/D-Bus на Linux).
5. **Изоляция опасных операций** в `veyon-worker`-процессах.
6. **Богатый набор функций** реализован плагинами (мониторинг, удалённое управление, демонстрация, блокировка, питание, сообщения, скриншоты, файлы, программы/сайты, сессии, WebAPI, LDAP, ключи аутентификации).
