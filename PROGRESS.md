# M4Dash — Portable progress

Обновлено: 2026-12-01

## Текущий приоритет

**v0.2.0 — Cross-Platform Web Architecture (экспериментальная ветка `feature/nuxt4-dashboard`).**

Переход на Rust Core + Axum + Nuxt 4 SPA. Единый веб-интерфейс для Windows/Linux/macOS. egui сохраняется как временный fallback.

**Основная ветка `dev/v0.1.0` (v0.1.57) — рабочая egui-версия, не изменена.**

Portable-версия Windows 11 x64. NSIS отложен. HOME-PC получает каждую успешную сборку в постоянный каталог `%LOCALAPPDATA%\M4Dash Portable` (мигрировано с `M4 PC Monitor Portable`, `settings.json` переносится); обновление сохраняет `settings.json`. Ярлык создаётся в разрешённой Windows Desktop-папке пользователя.

## Текущее состояние

- **2026-12-01: Полный редизайн GUI — Obsidian Amber.**
  - Цветовая палитра: `#101014` фон, `#1C1C23` карточки, `#FF8A00` акцент, `#FFB454` светлый акцент, `#B85B08` тёмный акцент.
  - Карточки: скругление 18px, padding 22px, тень (shadow), полупрозрачная граница.
  - Навигация: 4 вкладки (Датчики / Расположение / LLM / Общие), активная — ACCENT фон, скругление 11px.
  - Header: логотип 36px, заголовок 24px, версия приглушённая.
  - Sensor page: bento grid (CPU 50% + GPU 50%, RAM ~28% + MBR ~42% + Fans ~30%, Disks 50% + Network 50%).
  - Progress bars: gradient fill (ACCENT_LIGHT → ACCENT → ACCENT_DARK), высота 8px.
  - Sparkline: тоньше линия (1.2px), меньше fill (0.12).
  - Chip (layout page): скругление 8px, padding 20px.
  - Icon box: 44×44px (было 34×34).
  - Декоративный фон: оранжевая дуга top-right, радиальное свечение bottom-center, edge gradients.
  - LLM page: крупные показатели (30px), gradient progress bar.
  - General page: заголовок "Основные настройки", версия крупная (20px).
  - Titlebar: цвета обновлены под новую палитру.
  - **2026-12-01 06:04: Сборка Windows x86-64 (MinGW) успешна.**
    - `cargo build --release --locked --target x86_64-pc-windows-gnu` → exit 0.
    - Бинарник: PE32+ GUI x86-64, 6,4 МБ (stripped to external PDB).
    - Исправлен декоративный фон: `add_colored_triangle` → `colored_vertex` + `add_triangle` (epaint 0.31.1).
    - Бинарник передан на HOME-PC (`C:\Users\user\Desktop\HOST\M4Dash-test\M4Dash.exe`).
  - Все существующие функции сохранены: датчики, пользовательские названия, настройки, taskbar overlay, LLM, обновления.
  - Размер бинарника: ~6,4 МБ (release, stripped).
  - **LLM отображение:** Prefill/Decode phase badge в LLM-вкладке и taskbar; progress bar при Pp; sparkline TPS; prompt/generation tokens; final_speed_tps.

- Portable v0.1.14 установлена в постоянный каталог HOME-PC; `settings.json` сохранён, ярлык действителен, автозапуск выключен.
- Taskbar-вывод проверен на интерактивном рабочем столе: метрики CPU/GPU/сети/диска меняются, строка прижата вправо к стрелке области уведомлений. Принудительная перерисовка включена для изменений данных и оформления.
- Добавлены единицы MiB/s или Mb/s для суммарной сети и каждого диска; сетевые интерфейсы влияют на сумму только через чекбоксы, переименование интерфейсов убрано.
- Версия 0.1.15 в работе: кнопка импорта TTF/OTF в локальную папку `fonts` Portable, сохранение семейства/пути в `settings.json`, приватная регистрация только внутри процесса.
- В 0.1.16 выполняются правки из последних замечаний: 3 заданные группы taskbar, CPU в одну строку, скрывать выключенные элементы из порядка, удалить вкладку «Единицы», single-instance и runtime-диагностика CPU/RAM.
- **2026-12-01: Исправления по ревью (9 пунктов) + Native Blur + v0.1.57:**
  - accent_color helpers подключены к Settings.accent_color (все вызовы обновлены).
  - card_frame передаёт актуальные surface_opacity / glass_intensity.
  - Schema migration: `s.schema_version = 2` → `if s.schema_version < 3 { s.schema_version = 3; ... }` — пользовательские schema 2 не сбрасываются.
  - `ctx_total` — из API (RustingStrata возвращает `ctx` как ёмкость); fallback `DEFAULT_CTX_TOTAL = 190464`.
  - Prefill TPS: `(prompt_tokens - cached_tokens) * 1000 / prefill_ms` (некешированные токены).
  - `recent[]` TPS помечены «(last req)» в UI и taskbar — не live-метрики.
  - Strata API: конфиг `18082` (Ubuntu), HOME-PC RustingStrata — не путать.
  - Sparkline fill: убраны треугольные артефакты (intermediate bottom points).
  - Убран `glass_shadow` (треугольники по углам карточек).
  - Theme Engine: `Theme` struct с методами `accent()`, `accent_dim()`, `glass_fill()`, `glass_border()`.
  - **Native Blur (Desktop Acrylic):** `BackdropType` enum (Auto/Glass/Acrylic/Mica/Solid), `apply_backdrop()` через `DwmSetWindowAttribute` + `DWMWA_SYSTEMBACKDROP_TYPE` + `DwmExtendFrameIntoClientArea`, UI-селектор в General page.
  - **v0.1.57: Native Acrylic transparency fix:**
    - `ViewportBuilder::with_transparent(true)` на NativeOptions.
    - `clear_color()` → `[0.0, 0.0, 0.0, 0.0]` (fully transparent).
    - `m4_visuals`: `window_fill`/`panel_fill` → `gamma_multiply(0.85)` (semi-transparent).
    - `panel_frame` и `TopBottomPanel::top` → semi-transparent.
    - Удалён декоративный фон (оранжевая дуга/радиальное свечение) — перекрывал Acrylic.
    - `apply_backdrop` проверяет HRESULT и верифицирует через `DwmGetWindowAttribute`.
    - fallback: если Acrylic недоступен (Win10 без обновлений), egui semi-transparent fills работают как fallback.
  - **v0.1.56:** собран EXE (6.6 МБ), переустановлен на HOME-PC (`C:\Users\user\Desktop\HOST\M4Dash-test\M4Dash.exe`).
  - GitHub push: требует авторизации (SSH-ключ защищён паролем, gh token невалиден).

## Реализовано в Portable v0.1.6

- Настройки рядом с EXE (`settings.json`); файл создаётся при первом старте, запись через временный файл и атомарную замену.
- Рабочая галочка автозапуска в HKCU Run; default выключен.
- Двухстрочные колонки текста; viewport переводится в дочерний HWND `Shell_TrayWnd`, строки без автоматического переноса. Проверка фактического parent HWND ожидает интерактивный desktop-сеанс.
- Редактор порядка отображения; отдельные чекбоксы дисков и сетевых интерфейсов, пользовательские подписи блоков и устройств.
- Один суммарный сетевой блок: выбранные интерфейсы агрегируются по upload/download; чекбоксы интерфейсов только управляют включением в сумму и не создают taskbar-колонки.
- Отдельная вкладка настройки LM Studio.
- LibreHardwareMonitor sidecar для CPU Tctl/Tdie и сенсоров материнской платы (MPL-2.0); отдельный live probe на HOME-PC подтвердил реальные показания.
- Taskbar text child hosted by `Shell_TrayWnd` (not a topmost floating overlay); font family is selectable in Appearance; taskbar lines are no-wrap.
- CPU Tctl/Tdie проверен напрямую (~43.5°C); motherboard CPU sensor включён как fallback для CPU readout.
- Реальные показатели CPU utilization/frequency, RAM, volumes, network, NVIDIA GPU через NVML.
- Дисковые и сетевые скорости вычисляются из дельт счётчиков.
- Runtime state LM Studio из CLI/API; `lms.exe` запускается с `CREATE_NO_WINDOW`.
- Дочерний `lms.exe` завершается при закрытии приложения, не оставляя runtime-stream orphan.
- Portable app icon; отдельная иконка у desktop shortcut.
- На HOME-PC проверен запуск через фактический `.lnk` в интерактивном пользовательском сеансе; приложение оставлено запущенным.

## Текущие ограничения/дальнейшая проверка

- CPU temperature по-прежнему N/A в taskbar; два provider-процесса были активны из-за повторного запуска приложения. В 0.1.16 добавлены single-instance и диагностика этапов потока; подтвердить показание после обновления обязательно.
- Порядок показателей редактируется и сохраняется, но фактическое нажатие ↑/↓ ещё нужно проверить в открытом окне.
- На снимке HOME-PC LM Studio сообщила отсутствие загруженной модели; LLM token rate отсутствовал.
- Системный tray и тонкая настройка ширин колонок — дальнейшая работа.
- NSIS installer не изменяется в этой фазе.

## HOME-PC

- Постоянная папка: `%LOCALAPPDATA%\M4Dash Portable` (ранее `M4 PC Monitor Portable`).
- Desktop shortcut: `M4Dash.lnk`, путь Desktop получен из Windows Shell Known Folder API.
- Автозапуск HKCU Run отсутствует.
- Текущий экземпляр: M4Dash.exe, запущен через desktop shortcut; autostart выключен; TrafficMonitor не изменялся.
- `MainWindowHandle` при процессе иногда равен 0, хотя экранный снимок подтверждает открытое окно приложения и taskbar metrics. Последний taskbar capture показал актуальные ненулевые скорости и нагрузку.
- **VS Build Tools 2022 (частичная установка):**
  - `VC\Redist\MSVC\14.44.35112` — runtime библиотеки установлены.
  - `VC\Tools\MSVC` — **пусто** (компилятор cl.exe / link.exe не установлен).
  - `VC\Auxiliary\Build` — build scripts установлены.
  - Установка прервана до установки MSVC toolset; не удалять. Для полной сборки нужен `x86_64-pc-windows-msvc` toolchain или MinGW cross-compile (текущий метод).
- **Тестовая сборка:** `C:\Users\user\Desktop\HOST\M4Dash-test\` — M4Dash.exe + Portable файлы (ico, sensors, LHM DLL, license, icons/). Не заменять рабочий экземпляр без согласования.
