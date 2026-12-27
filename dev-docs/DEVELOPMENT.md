# Разработка FLC-IC в Docker — P0.1

## Назначение и границы

Окружение предназначено для установки зависимостей, frontend-проверок, сборки статического
интерфейса и доступных Rust-проверок в Linux. Исходники редактируются на хосте или через
Dev Containers. Все команды ниже запускаются из корня репозитория в PowerShell, если
не указано иное. Установка Bun, Rust, Node.js и Visual Studio Build Tools на Windows не нужна.

P0.1 не реализует кеш, перехват запросов, Windows-сборку или release automation.
Приложение, его идентификатор, updater, зависимости и lock-файлы не изменены.
Инструкции `TECH_DESIGN.md`, раздел 3.1, описывают последующую нативную проверку P0;
для текущей задачи применяется явно заданный Docker-first процесс без переключения веток.
PRD и TECH_DESIGN сохранены без изменений.

## Аудит исходного проекта

Проверена ветка `poc/local-asset-cache`, исходный HEAD
`e5f2fe5139b5b038f587be6b7c56c6e954d1c8dd`. Тег `flc-v9.0.8` указывает на
`dde9d637a92e207a8e425bebac429002a5e66a25`. До P0.1 отличие от тега составляли
только `AGENTS.md`, `dev-docs/PRD.md` и `dev-docs/TECH_DESIGN.md`.

| Компонент     | Фактический источник и версия                                                                                                                                        |
| ------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Bun           | `package.json`: `packageManager: bun@1.4.0`; `bun.lock`: формат 2                                                                                                    |
| Rust / Cargo  | Edition 2024; `rust-version` и rust-toolchain не заданы; CI использует `stable`. Минимум edition — Rust 1.85, но это не доказанный MSRV всего графа зависимостей     |
| Tauri         | `Cargo.lock`: `tauri 3.0.0-alpha.6`, `tauri-build` / `tauri-utils 3.0.0-alpha.4`; `bun.lock`: CLI `3.0.0-alpha.6`, API `3.0.0-alpha.3`                               |
| Windows       | `tauri-runtime-wry 3.0.0-alpha.6`, `wry 0.57.4`, `webview2-com` / `webview2-com-sys 0.39.1`, `windows-core 0.62.2`                                                   |
| Linux / macOS | `tauri-runtime-cef 3.0.0-alpha.7`; `cef` / `cef-dll-sys 154.5.0+154.0.34`                                                                                            |
| Linux GTK     | `gtk4` / `gdk4 0.11.5`; CI устанавливает `libgtk-4-dev`. Dialog использует `xdg-portal`, GTK 3 backend отключён в исходном manifest                                  |
| Frontend      | `bun.lock`: Svelte 5.60.2, SvelteKit 3.5.0, Vite 8.4.1, TypeScript 6.0.3                                                                                             |
| Проверки      | `check`: Svelte sync + svelte-check; `lint`: Prettier, затем ESLint; `build`: Vite. Отдельного test script, тестовых файлов и Rust `#[test]` в исходниках не найдено |

`src/routes` и `src/lib` содержат Svelte/TypeScript UI. `src-tauri/src/lib.rs`
создаёт внешнее игровое окно в `open_webview` и выбирает движок через `cfg`.
`src-tauri/src/main.rs` содержит CEF entry point для Linux/macOS.
`build.rs` размещает CEF runtime рядом с исполняемым файлом; в исходнике уже есть
обход нового Cargo build-dir layout и отсутствующих ANGLE-файлов CEF 154.
Это существующий код, в P0.1 он не меняется.

После загрузки crates проверены их реальные `Cargo.toml` и build scripts:
Tauri и `tauri-runtime-cef` требуют Rust >= 1.95; это нижняя граница, а не проверка
совместимости всего графа на 1.95. `gtk4-sys` требует GTK >= 4.0 без дополнительных
version features. В контейнере установлен GTK 4.22.4. `cef-dll-sys` на Linux скачивает
дистрибуцию с `cef-builds.spotifycdn.com` в `OUT_DIR` внутри Cargo target, копирует runtime
и линкует `libcef.so`. Вызов CMake/Ninja для wrapper выполняется в других платформенных
ветках этого build script; для выбранной Linux-цели они не устанавливаются.

README с `pnpm` и ссылкой на Tauri v1 устарел относительно manifest/lock/CI.
Команды сборки в `tauri.conf.json` вызывают Bun; `frontendDist` — `../build`.
WebView2 COM crate не фиксирует версию установленного браузерного Runtime:
её нужно отдельно записать при испытании на Windows.

Node.js используется функцией запуска локального Foundry-сервера в приложении.
Эта функция не нужна для проверок исходников. В dev image Node.js не устанавливается;
совместимость инструментов с Bun проверяется фактическими командами ниже.

## Состав окружения

- Ubuntu 26.04, как в существующем Linux CI.
- Bun 1.4.0 из официального `oven/bun`.
- Rust и Cargo 1.100.1 из официального `rust:1.100.1-slim-trixie`, rustfmt и Clippy.
- Git, CA certificates и curl; GCC/G++/Make (`build-essential`), pkg-config и GTK 4
  с их системными зависимостями.
- `libnss3`, `libatk-bridge2.0-0t64`, `libasound2t64` и их зависимости: конкретные
  отсутствующие библиотеки определены через `ldd` загруженного `libcef.so`.
- Пользователь `dev`, UID/GID `10001:10001`, без sudo. Root используется только при сборке image.
- `CARGO_BUILD_JOBS=4` ограничивает параллелизм тяжёлой первой сборки.

Три базовых image закреплены тегами и manifest digest в `docker/dev/Dockerfile`.
Rust 1.100.1 — выбранная версия окружения, а не заявленный upstream MSRV.
APT-пакеты берутся из репозиториев Ubuntu 26.04 с текущими исправлениями: их версии
не закреплены snapshot-репозиторием. Это не побитово воспроизводимый image;
версии языковых инструментов и зависимости приложения закреплены.

Справочные источники: [Bun 1.4](https://bun.com/blog/bun-v1.4),
[Rust release notes](https://doc.rust-lang.org/releases.html),
[Docker volumes](https://docs.docker.com/engine/storage/volumes/).
Для Tauri 3 alpha приоритет имеют исходные manifest, lock и скачанные исходники crates,
а не инструкции Tauri 2.

## Требования к хосту

Windows 11 x64, Docker Desktop с WSL2 backend и Linux containers, Docker Compose,
Git и доступ к Docker Hub, Ubuntu package mirrors, npm, crates.io и хранилищу CEF.
Для VS Code опционально расширение Dev Containers. IDE не обязательна.

Практический стартовый бюджет Docker: 4 CPU, 8–16 ГиБ RAM и не менее 30 ГиБ свободного
места. Это рекомендация для первой компиляции, не измеренный минимум.
CEF существенно увеличивает загрузку и объём диска: проверенный `libcef.so` занимает
1 455 021 248 байт. При OOM уменьшите `CARGO_BUILD_JOBS` до 2.

## Первый запуск и ежедневная работа

```powershell
docker desktop start
docker version
docker compose version
docker compose config --quiet
docker compose build dev
docker compose up -d dev
docker compose exec dev bash
```

Последняя команда открывает интерактивный shell. `exit` возвращает в PowerShell;
контейнер продолжает работать. Для выполнения отдельных команд shell открывать не нужно:

```powershell
docker compose exec -T dev bun --version
docker compose exec -T dev rustc --version
docker compose exec -T dev cargo --version
docker compose exec -T dev git --version
docker compose exec -T dev id
docker compose exec -T dev bun install --frozen-lockfile
docker compose exec -T dev bun run check
docker compose exec -T dev bun run lint
docker compose exec -T dev bun run build
docker compose exec -T dev cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
docker compose exec -T dev cargo check --locked --manifest-path src-tauri/Cargo.toml
docker compose exec -T dev cargo test --locked --manifest-path src-tauri/Cargo.toml
```

Каждую проверку запускайте отдельно и записывайте её код возврата. Ошибка lint
не отменяет необходимость отдельно проверить build. `prepare` в исходном package.json
маскирует ошибку sync через `|| echo ''`; успешный install сам по себе не доказывает
исправность Svelte-конфигурации. Не запускайте `bun run format` для исправления baseline.

Frontend dev server:

```powershell
docker compose exec dev bun run dev --host 0.0.0.0
```

Откройте `http://localhost:1420`. Порт публикуется только на loopback хоста.
Обычная вкладка браузера позволяет разрабатывать интерфейс, но не предоставляет
Tauri IPC: операции окон, файлов, shell и updater требуют нативного приложения.
При проблемах file watching на Windows используйте сохранение/перезапуск dev server;
переезд рабочей копии в WSL filesystem можно рассмотреть отдельно.

## Dev Containers

Откройте репозиторий в VS Code и выполните **Dev Containers: Reopen in Container**.
`.devcontainer/devcontainer.json` использует тот же `compose.yaml`, сервис `dev`
и `/workspace`; отдельный image или второй набор сервисов не создаётся.
`postCreateCommand` выполняет frozen install. UID rewriting отключён, чтобы сохранить
права volumes. Закрытие Dev Container останавливает Compose согласно `shutdownAction`.
Обычный `docker compose up -d dev` работает независимо от IDE.

## Файлы и volumes

| Mount                                          | Назначение                                           |
| ---------------------------------------------- | ---------------------------------------------------- |
| `.:/workspace`                                 | Исходники; правки из контейнера сохраняются на хосте |
| `node_modules` → `/workspace/node_modules`     | Только Linux frontend-зависимости                    |
| `bun_cache` → `/home/dev/.bun/install/cache`   | Кеш установки Bun                                    |
| `cargo_registry` → `/home/dev/.cargo/registry` | Registry index, архивы и исходники crates            |
| `cargo_git` → `/home/dev/.cargo/git`           | Git-зависимости Cargo, даже если сейчас пусто        |
| `rust_target` → `/workspace/src-tauri/target`  | Cargo outputs, отдельно от Windows target            |
| `svelte_kit` → `/workspace/.svelte-kit`        | Генерируемые данные SvelteKit                        |
| `tauri_gen` → `/workspace/src-tauri/gen`       | Генерируемые Tauri schemas                           |

Дополнительные два volumes предотвращают смешивание служебных файлов между ОС.
Docker может создать пустые каталоги mount points на хосте, но содержимое остаётся
в volumes. Владельцы директорий заданы в image; при первом создании пустого volume
Docker переносит эти права. Root-entrypoint и рекурсивный chown bind mount не нужны.
Существующие volumes сохраняют прежние права; смена UID требует отдельной миграции.

Git внутри image доверяет только `/workspace` (`safe.directory`), нормализует CRLF
при чтении через `core.autocrlf=input` и не считает Windows mode bits изменениями
(`core.filemode=false`). Настройки Git на хосте не меняются. Git внутри контейнера
видит Linux schemas из `tauri_gen` вместо tracked Windows schemas: это ожидаемое
отличие представления, а не правка Windows-файлов. Проверяйте итоговый diff и выполняйте
разрешённые Git-операции с индексом на хосте; не добавляйте автоматически `src-tauri/gen`
из контейнера. В P0.1 никаких коммитов нет.

`build/` намеренно остаётся на bind mount: adapter-static удаляет этот каталог целиком,
а удаление корня volume приводит к `EBUSY`. Здесь находятся переносимые HTML/CSS/JS/fonts,
а не Linux native dependencies. Каталог игнорируется Git; каждая frontend-сборка заменяет
его содержимое. Не запускайте Linux- и Windows-сборки одновременно в одной рабочей копии;
перед нативной сборкой другой ОС заново выполните её frontend build. У `src-tauri/gen`
volume скрывает исходные tracked Windows schemas, Linux генерирует собственные внутри volume.

Сеть — обычная Compose bridge. Privileged mode, host network, Docker socket,
домашний каталог Windows и credentials не монтируются. `.dockerignore` пропускает
в build context только Dockerfile; исходники и секреты в image не копируются.
Bind mount предоставляет dev-процессам доступ к рабочей копии, включая её локальные файлы.

Проверка фактических mounts и изоляции:

```powershell
docker compose ps
docker inspect (docker compose ps -q dev) --format '{{json .Mounts}}'
docker compose exec -T dev sh -c 'test -w node_modules && test -w src-tauri/target && test -w /home/dev/.cargo/registry && test -w /home/dev/.cargo/git && test -w /home/dev/.bun/install/cache'
```

## Остановка, пересборка и очистка

```powershell
docker compose stop dev
docker compose up -d dev
docker compose build --pull dev
docker compose up -d --force-recreate dev
```

Обычная пересборка или `docker compose down` сохраняет named volumes. Для полного
сброса зависимостей, кешей и результатов сборок именно этого Compose-проекта:

```powershell
docker compose down --volumes
docker compose build --no-cache dev
docker compose up -d dev
docker compose exec -T dev bun install --frozen-lockfile
```

`down --volumes` удаляет все перечисленные volumes без восстановления, но не исходники
bind mount. Сохраните нужные артефакты заранее. Не используйте глобальный `docker system prune`
для очистки этого проекта. Не выполняйте установку от root: это создаёт проблемы с правами.

## Платформы и существующий CI

| Проверка                                           | Где выполняется и что доказывает                                                                  |
| -------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| Frozen install, Svelte check, lint, frontend build | Linux Docker; проверка frontend-инструментария                                                    |
| Rust fmt                                           | Linux Docker, без CEF-компиляции                                                                  |
| Cargo check/test текущего приложения               | Linux Docker, но граф зависит от CEF/GTK 4; это не чистое платформонезависимое ядро               |
| CEF GUI, GPU, dialogs, звук, AppImage              | Нативная Linux-сессия и отдельный набор runtime/bundling-зависимостей; в P0.1 GUI не подключается |
| Windows MSVC build                                 | План P0.2: GitHub Actions Windows runner                                                          |
| WebView2, вход в Foundry, окна, инкогнито, запросы | Реальная Windows-система и отдельный тестовый профиль; Linux этого не проверяет                   |

`publish.yml` собирает Windows/macOS/Linux и публикует draft release на ветке `release`
или по ручному запуску, имеет `contents: write` и использует секреты подписи.
`test-linux.yml` запускается вручную или на ветке `test`, собирает AppImage и сохраняет
artifact на 7 дней, но также передаёт signing secrets. Оба используют Rust `stable`
и Bun `latest`; отдельного Windows baseline workflow и обязательных lint/test шагов нет.
В P0.1 эти workflows не изменялись и не запускались.

Для P0.2 рекомендуется отдельный ручной workflow с `contents: read`, закреплёнными
Bun/Rust и Windows runner с MSVC. Установка через frozen lock, frontend check/lint/build,
Cargo check/test и сборка без подписи/публикации; артефакт привязывается к SHA и сохраняет
логи. Сначала проверить точный CLI alpha и способ отключения updater artifacts в
временной конфигурации сборки, не запускать release action с ключами upstream.
Перед передачей исполняемой сборки нужно отдельно согласовать изоляцию идентификатора
и отключение upstream updater согласно AGENTS.md. Эти изменения запрещены текущей
задачей, поэтому P0.1 ограничен рекомендациями. Wine и эмуляция WebView2 не используются.

## Контрольные результаты и ограничения

Проверено 27 декабря 2026 года на Windows / Docker Desktop, Linux x86_64,
Docker Engine 29.10.2, Compose 5.8.1. Docker VM предоставляла около 31 ГиБ RAM.
Первоначально daemon был остановлен; `docker desktop start` восстановил доступ.

| Команда / проверка                                                                   | Фактический результат                                                                          |
| ------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------- |
| `docker compose config --quiet`                                                      | PASS, exit 0                                                                                   |
| `docker compose build dev`                                                           | PASS, финальный image собран; базовые image доступны по закреплённым digest                    |
| `docker compose up -d dev`, `up -d --force-recreate dev`, `compose ps`               | PASS, сервис запущен и пережил пересоздание                                                    |
| `bun --version`, `rustc --version`, `cargo --version`, `git --version`               | 1.4.0 / 1.100.1 / 1.100.1 / 2.53.0                                                             |
| GCC, pkg-config, GTK, Tauri CLI                                                      | 15.2.0 / 2.5.1 / 4.22.4 / 3.0.0-alpha.6                                                        |
| `id`, `docker inspect`, запись пробных файлов в volumes                              | PASS, UID/GID 10001, семь writable volumes; privileged=false, обычная bridge network           |
| Запись host → container → host                                                       | PASS, временный файл получил обе записи; пробный файл удалён                                   |
| Пересоздание контейнера и чтение маркеров volumes                                    | PASS, все семь маркеров сохранились; после проверки удалены                                    |
| `bun install --frozen-lockfile`                                                      | PASS, первая установка 183 пакетов за 12,28 с; повторная после пересоздания — без изменений    |
| `bun run check`                                                                      | PASS, 0 ошибок, 0 предупреждений, в том числе после пересоздания                               |
| `bun run lint`                                                                       | FAIL, exit 1: 52 прежних файла отмечены Prettier; ESLint в этом script не достигается          |
| `bun node_modules/eslint/bin/eslint.js .`                                            | PASS, exit 0, проверен отдельно без изменения lint script                                      |
| `bun run build`                                                                      | PASS после исправления mount `build/`; adapter-static записал сайт в `build`                   |
| `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`                          | PASS, exit 0                                                                                   |
| `cargo check --locked --manifest-path src-tauri/Cargo.toml`                          | PASS; первый запуск с загрузкой CEF — 3 мин 08 с, повторный — 4,82 с                           |
| `cargo test --locked --manifest-path src-tauri/Cargo.toml`                           | PASS; первый запуск — 2 мин 34 с, повторный — 7,45 с. Lib, bin и doc-tests: везде **0 тестов** |
| `ldd` фактически загруженного `libcef.so`                                            | После добавления runtime libraries нет `not found`                                             |
| `bun run dev --host 0.0.0.0` и HTTP-запрос с Windows на `127.0.0.1:1420`             | PASS, HTTP 200; сервер остановлен ограничителем `timeout --signal=INT 30s`                     |
| Проверка форматирования новых JSON/YAML/Markdown и AGENTS                            | PASS; форматировались только новые файлы                                                       |
| `git diff --check`, сравнение исходников/manifests/locks/workflows с тегом           | PASS; функциональные файлы и исходные locks не изменены                                        |
| VS Code Reopen in Container, CEF GUI, Windows/MSVC/WebView2, Foundry, GitHub Actions | NOT RUN; JSON и связь Dev Container с Compose проверены, интерактивный IDE-сеанс не проводился |

Оценки времени — вывод инструментов на этом стенде, не SLA и не сравнительный benchmark.
После check/test Rust target занимал около 12 ГиБ, Cargo registry 435 МиБ,
node_modules 252 МиБ, Bun cache 288 МиБ; размер image около 2,6 ГБ без build cache.
CEF archive `154.0.34+g14c5a08+chromium-154.0.8037.98_linux64_minimal.tar.bz2`
занимает 326 489 962 байта. Это размер файла, не измерение фактического сетевого трафика.
Разные Cargo fingerprints могут иметь отдельные копии CEF в `OUT_DIR`, поэтому первый
check и test скачивали дистрибуцию отдельно. Очистка Rust target удаляет также CEF.

### Baseline issues

1. В Windows checkout `core.autocrlf=true`; 50 проверяемых файлов имеют CRLF при LF
   в Git. Prettier ожидает LF. Текущий `bun run lint` дополнительно отмечает два
   существующих документа `dev-docs/PRD.md` и `dev-docs/TECH_DESIGN.md`.
2. Для отделения этих случаев внутри контейнера проверен временный `git archive HEAD`
   с исходными LF: Prettier отмечает только эти два документа. Проверен также
   `git archive flc-v9.0.8`: `bun run check` и **полный** `bun run lint` проходят.
   Таким образом, дефект lint функционального кода upstream не установлен.
   Исходные файлы и настройки checkout не исправлялись; новый DEVELOPMENT отформатирован.
3. README не соответствует действующему Bun/Tauri 3 setup. В CI плавающие версии
   Bun/Rust и отсутствуют обязательные отдельные lint/test gates.
4. В исходном приложении нет исполняемых unit/doc tests. Успешный Cargo test
   подтверждает компиляцию и запуск harness, но не поведение Foundry или окон.

Повторить сравнение baseline можно в shell контейнера; это только временная копия,
без checkout, смены ветки или правки рабочего дерева:

```bash
baseline_dir=$(mktemp -d /tmp/flc-baseline.XXXXXX)
git archive flc-v9.0.8 -o "$baseline_dir/source.tar"
tar -xf "$baseline_dir/source.tar" -C "$baseline_dir"
rm "$baseline_dir/source.tar"
ln -s /workspace/node_modules "$baseline_dir/node_modules"
cd "$baseline_dir"
bun run check
bun run lint
cd /workspace
```

Для диагностики текущего committed baseline замените тег на `HEAD`.
Временные копии лежат в disposable filesystem контейнера и удаляются при пересоздании.
Это диагностика происхождения ошибок, а не замена проверки текущего рабочего дерева.

### Исправленные проблемы самого окружения

- Volume на `/workspace/build` вызвал `EBUSY` в adapter-static. Mount убран,
  повторная сборка прошла; дополнительный пробный volume удалён.
- `ldd` обнаружил восемь отсутствующих библиотек NSS/NSPR, ATK/AT-SPI и ALSA.
  Добавлены три прямых runtime-пакета и их зависимости; повторный `ldd` прошёл.
  Пустые Cargo tests проходили и без загрузки CEF в процесс, поэтому сам по себе
  их успех не доказывал полноту runtime libraries.
- Docker Desktop выставляет другой владелец bind mount: Git выдавал dubious ownership.
  В image добавлено узкое доверие `/workspace`, а также container-only настройки
  CRLF/mode bits. Маска доверия `*` не используется.

### Устранение распространённых ошибок

| Симптом                                                      | Действие                                                                                                                                                                                      |
| ------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `dockerDesktopLinuxEngine` не найден                         | Запустить Docker Desktop, проверить `docker version` и Linux containers; не устанавливать инструменты на хост вместо контейнера                                                               |
| `EACCES` в volumes                                           | Проверить `id`, `docker inspect` и `stat`; не запускать install от root. Для ненужных старых кешей применить описанный сброс volumes                                                          |
| Prettier сообщает о многих неизменённых файлах               | Проверить на хосте `git ls-files --eol` и baseline выше. Согласовать отдельное изменение line-ending policy, не делать массовый format в P0.1                                                 |
| CEF download / crates.io timeout, TLS error                  | Проверить доступ сети Docker, proxy и доверенные сертификаты, повторить locked-команду. Не отключать TLS и не подставлять произвольную версию CEF                                             |
| Rust build завершился OOM / нет места                        | Уменьшить параллелизм через `docker compose exec -e CARGO_BUILD_JOBS=2 dev cargo check --locked --manifest-path src-tauri/Cargo.toml`, увеличить ресурсы VM или удалить ненужные кеши проекта |
| Порт 1420 занят                                              | Остановить другой локальный dev server или отдельно согласовать изменение host port в Compose; Tauri ожидает внутренний порт 1420                                                             |
| Git в контейнере показывает изменённые/отсутствующие schemas | Это overlay `tauri_gen`; проверить исходные файлы и итоговый diff на хосте, не stage эти виртуальные различия                                                                                 |
| Браузер сообщает об отсутствии Tauri IPC                     | Обычная вкладка не является нативным приложением; проверять соответствующие действия в Windows baseline следующего этапа                                                                      |

### Статус критериев приёмки P0.1

| Критерий                                                         | Статус                                                               |
| ---------------------------------------------------------------- | -------------------------------------------------------------------- |
| Docker image успешно собирается                                  | Выполнен                                                             |
| Сервис dev запускается                                           | Выполнен, оставлен работающим                                        |
| Доступны Bun, Rust, Cargo, Git                                   | Выполнен                                                             |
| Исходники доступны через bind mount                              | Выполнен                                                             |
| Изменения исходников сохраняются на хосте                        | Выполнен, проверена двусторонняя запись                              |
| Зависимости и кеши сохраняются в отдельных volumes               | Выполнен, проверено пересозданием; host node_modules/target пусты    |
| Frozen install проходит                                          | Выполнен                                                             |
| Frontend-проверки и сборка выполнены, результаты документированы | Выполнен; lint имеет описанный baseline FAIL, остальные команды PASS |
| Возможность Rust-проверок исследована и документирована          | Выполнен; check/test/fmt PASS, 0 тестов, GUI не проверен             |
| DEVELOPMENT.md создан                                            | Выполнен                                                             |
| AGENTS.md дополнен                                               | Выполнен, прежние инструкции сохранены                               |
| Функциональный код FLC не изменён                                | Выполнен                                                             |
| Исходные lock-файлы не изменены                                  | Выполнен                                                             |

Изменены только `AGENTS.md` и новые `docker/dev/Dockerfile`, `compose.yaml`,
`.dockerignore`, `.devcontainer/devcontainer.json`, `dev-docs/DEVELOPMENT.md`.
Следующий шаг — решение владельца о P0.2; его реализация и запуск CI в P0.1 не выполнялись.
