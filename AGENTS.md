# AGENTS.md — TeaSup (Next-Gen Veyon)

Проект: система управления компьютерным классом для Windows 10/11 (13 ПК, включая учительский; только Windows; без kernel-drivers).
Стеки: Rust Agent (Windows-служба SYSTEM) + Rust Master (Tauri 2 / Slint) + общий Cargo workspace. См. `DEVELOPMENT_PLAN.md`, `Veyon_Audit.md`.

## 1. Базовые правила экономии токенов

1. **Сначала карта проекта (Graphify).** Перед любым кодпоиском (grep/read) по вопросам об архитектуре, связях, символах — сначала `graphify query`, `graphify path`, `graphify explain` или Graphify MCP (`query_graph`, `get_node`, `affected`) и только потом читать исходники. Подробности — в разделе `## graphify` ниже.
2. **Не перечитывать уже изученное.** Не открывать заново файлы/блоки, содержимое которых уже есть в контексте; ссылаться на них и дочитывать только нужные строки (offset/limit, grep).
3. **Минимально необходимый код (Ponytail).** Реализовывать самый маленький полный объём: без лишних абстракций, опций, «на будущее», воды. Не сокращать валидацию, безопасность и обработку ошибок. Плагин Ponytail (`@dietrichgebert/ponytail`) активен по умолчанию на уровне `full`; переключение — `/ponytail lite|full|ultra|off`.
4. **Один ответ — по делу.** Итог: что сделано, где, что не проверено/риски.
5. **После изменения кода** — `graphify update .` (AST-only, без стоимости LLM) и обязательные проверки (`cargo test`, `clippy`).

## 2. Таблица маршрутизации скиллов

Перед выполнением профильной задачи **обязательно** прочитать соответствующий `SKILL.md` из `.opencode/skills/` через инструмент `skill`.

| Триггер / задача | Скилл |
|---|---|
| Планирование фич, декомпозиция, приёмка | `planning-and-task-breakdown`, `using-agent-skills` |
| ТЗ/спецификация до кода | `spec-driven-development` |
| Пошаговая реализация вертикальными срезами | `incremental-implementation` |
| Релиз, публикация, CI/CD, git | `shipping-and-launch`, `ci-cd-and-automation`, `git-workflow-and-versioning` |
| Работа с `agent`/`service`/`worker`, сетью, IPC, Tokio, TLS/QUIC, async | `rust-async-patterns` |
| Работа с `master` (GUI учителя), IPC-командами Tauri, окнами, WebView | `tauri-architecture`, `tauri-core-architecture` |
| Написание/доработка тестов, граничные случаи, проверка фиксов | `write-rust-tests`, `test-driven-development` |
| Аудит кода, рефакторинг, безопасность (`SYSTEM`-служба, ConPTY, USBSTOR, WFP/Firewall) | `find-bugs`, `ponytail-review`, `security-and-hardening` |
| Проектирование API/границ модулей, протокола | `api-and-interface-design` |
| Отладка падений/ошибок | `debugging-and-error-recovery` |
| Производительность, логирование, ADR/документация | `performance-optimization`, `observability-and-instrumentation`, `documentation-and-adrs` |
| Упрощение/рефакторинг, стандарты качества | `code-simplification`, `constraint-driven-development` |
| UI/Tauri фронтенд | `frontend-ui-engineering` |
| Контекст/правила проекта | `context-engineering` |

Примечание: скиллы `ponytail*` — из нативного плагина `./vendor/ponytail`; `graphify` — установлен Graphify CLI; остальные — в `.opencode/skills/`.

## 3. Ограничения проекта (напоминание)

- Никаких kernel-mode драйверов; всё в user-space от службы `SYSTEM`.
- Windows 10/11 x64; Linux-агент не требуется; миграция из Veyon необязательна.
- Канал связи: TLS 1.3 + Ed25519 challenge-response; авторизация по allow-list мастеров.
- Опасные операции (терминал, файлы, пользовательские процессы) — в отдельном helper-процессе сессии пользователя, не в SYSTEM.

## 4. graphify

This project has a knowledge graph at graphify-out/ with god nodes, community structure, and cross-file relationships.

When the user types `/graphify`, use the installed graphify skill or instructions before doing anything else.

Rules:
- When graphify-out/graph.json exists, run `graphify query "<question>"` before your first grep, search or source-file read for a codebase question, and put this rule in every subagent prompt that explores code. Read raw files only for lines the graph or an earlier read already located. Use `graphify path "<A>" "<B>"` for relationships and `graphify explain "<concept>"` for focused concepts. When the answer is under a Markdown heading, `graphify section "<heading>"` prints that section's text, so the .md need not be opened. These return a scoped subgraph, usually much smaller than GRAPH_REPORT.md or raw grep output.
- Dirty graphify-out/ files are expected after hooks or incremental updates; dirty graph files are not a reason to skip graphify. Only skip graphify if the task is about stale or incorrect graph output, or the user explicitly says not to use it.
- If graphify-out/wiki/index.md exists, use it for broad navigation instead of raw source browsing.
- Read graphify-out/GRAPH_REPORT.md only for broad architecture review or when query/path/explain do not surface enough context.
- After modifying code, run `graphify update .` to keep the graph current (AST-only, no API cost).
- A committed graphify-out/graph.json is rewritten whole on every build, so a large diff to it in a pull request is expected. Do not flag it as churn or suggest skipping the graph rebuild or its hooks.
