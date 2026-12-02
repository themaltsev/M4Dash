# M4 Design System — Obsidian Glass

Version: 1.0.0 · Status: proposed baseline · Language: RU

Единый визуальный стандарт для приложений M4: m4proxy, M4Dash, CRMIUS, Fixdevice и будущих продуктов. Документ задаёт общий язык интерфейсов, а не одинаковые экраны. Продукт может иметь собственный логотип, стартовый акцент и плотность данных.

## 1. ДНК дизайна

- Premium glassmorphism: глубокий фон, полупрозрачные поверхности, мягкое рассеянное свечение, тонкие границы, чистая типографика.
- Вдохновение: современные интерфейсы Apple, Windows Fluent и Awwwards; не копировать конкретный продукт.
- Functional first: эстетика подчёркивает содержание. Минимум визуального шума, максимум ясности.
- Bento Grid для dashboard, компактные списки для данных, логичные секции настроек.
- Один пользовательский акцент на весь продукт. Семантические цвета статусов независимы от него.
- Dark / Light / System; тёмная тема — основной визуальный референс, светлая — полноценный режим.

## 2. Дизайн-токены

Все компоненты используют семантические токены, а не жёстко заданные цвета в локальных виджетах. Значения ниже — стартовые, не результаты замера текущего m4proxy.

| Token | Dark | Light |
|---|---|---|
| background | #101014 | #EEF0F4 |
| surface_fallback | #1C1C23 | #FFFFFF |
| surface_glass | rgba(28,28,35,0.72) | rgba(255,255,255,0.76) |
| surface_elevated | rgba(43,43,52,0.88) | rgba(255,255,255,0.94) |
| border | rgba(255,255,255,0.10) | rgba(20,25,40,0.12) |
| text_primary | #F4F4F5 | #191A22 |
| text_secondary | #B5B5BF | #4B4D59 |
| text_muted | #9696A2 | #626571 |
| accent_default | #FF8A00 | #FF8A00 |
| accent_light_default | #FFB454 | #FFB454 |
| success | #38C98B | #16794F |
| warning | #FFB454 | #925000 |
| danger | #FF626D | #BB293C |
| info | #69A7FF | #245FB7 |

Accent-derived tokens: accent, accent_hover, accent_pressed, accent_soft, accent_border, accent_glow, on_accent. Генерировать централизованно из выбранного RGB с корректировкой контраста. Цвет текста поверх акцента подбирать по контрасту, не всегда белый. Статусы сохраняют собственный смысл и имеют текст/иконку, а не только цвет.

Предустановки (предложение): Amber #FF8A00, Blue #438EFF, Violet #956BFF, Emerald #25C98A, Cyan #22B8CF, Rose #F45D85; Custom RGB/HEX. Пользовательский цвет сохраняется между перезапусками. Семантические цвета системных статусов независимы от акцента. Для M4Dash веб-шапка и cPush используют адаптивную цветовую обработку логотипа; исходный логотип и нативная иконка не изменяются.

### Геометрия и типографика

- Сетка отступов: 4, 8, 12, 16, 20, 24, 32, 48 logical px/dp.
- Внешний отступ: desktop 24, mobile 16. Gap карточек: 16–20. Padding карточек: 16–24.
- Радиусы: chips 8–12, input/button 10–12, cards 16–20, dialogs 20–24.
- Основной текст 14–16, вторичный 13–14, подписи 12–13, заголовок карточки 16–18, страницы 24–32, ключевая метрика 28–40. Масштабировать с DPI/настройками ОС.
- Шрифт: системный Segoe UI Variable / Segoe UI на Windows; system-ui на web; Inter допустим при наличии лицензии и поддержки кириллицы. Цифры метрик по возможности tabular.
- Иконки: единый outline-стиль, 18–24 px, stroke 1.5–2. Без случайных emoji в интерфейсе. Подписывать неоднозначные действия.

## 3. Glass / Blur / Background

Фон — не просто плоский чёрный прямоугольник. Предпочтителен настоящий backdrop blur (размытие содержимого позади поверхности/окна), полупрозрачные карточки, тонкая обводка, мягкая глубина. Свечение не конкурирует с текстом. Не использовать видимые треугольники, концентрические кольца, резкие полигональные границы, жирные неоновые рамки.

- Web: CSS backdrop-filter: blur(20px) saturate(115%) как стартовая настройка; fallback на непрозрачный surface_fallback. Не применять filter: blur к тексту или целой странице. Избегать множества перекрывающихся blur-слоёв.
- Windows desktop: предпочесть поддерживаемый нативный backdrop (например Desktop Acrylic на совместимых системах), проверить compositor, прозрачность окна и renderer. Mica — альтернативный системный материал, не эквивалент размытия рабочего стола в реальном времени. Использовать документированные API, совместимые с установленными версиями библиотек. Не обещать эффект без проверки на реальном Windows.
- Rust/egui: единый theme module + общие функции для Frame/виджетов; прозрачность карточки и прозрачность framebuffer — разные задачи. Нативный backdrop требует корректной композиции окна. При несовместимости — непрозрачный fallback, не выдавать декоративный градиент за настоящий blur. Проверить локальный API перед использованием Mesh/Painter; заливку графиков строить без пересекающихся треугольников.
- Настройки: Glass/Blur on/off, opacity поверхности (старт 72% dark/76% light, диапазон 55–100%), intensity только если платформа действительно позволяет её менять. Fallback при отключённой прозрачности, unsupported OS, high contrast или низкой производительности. Не размывать контент. Не менять глобальные настройки Windows.

## 4. Паттерны компонентов

| Компонент | Паттерн |
|---|---|
| App shell | Чистый header, логотип, навигация, единый контентный контейнер |
| Навигация | Иконка + текст, активный pill с accent_soft или акцентной заливкой |
| Card | Полупрозрачная поверхность, тонкая обводка, заголовок, контент, аккуратный footer |
| Bento | Пропорции по содержанию, ровные края, адаптивное число колонок, без пустых гигантских блоков |
| Button | Primary accent, secondary glass, tertiary text, destructive danger; hover/pressed/focus/disabled/loading |
| Switch | Скруглённый track, видимый thumb, понятная подпись, акцент только в on |
| Checkbox | Чёткая квадратная форма 18–20 px, скругление 4–6, галочка в выбранном состоянии |
| Radio/chips | Один выбор — radio/single select; несколько — checkbox/multi select |
| Inputs | Единая высота 36–44, label, focus border, inline error, placeholder не заменяет label |
| Slider | Акцентный заполненный track, нейтральный остаток, число и единица рядом |
| Settings | Название слева, control справа; пояснение под названием; на узком экране control снизу |
| Dialog | Glass/solid panel, затемнение фона, заголовок, явные действия, Esc и keyboard focus |
| Progress | Значение + единица + скруглённая шкала; неизвестный прогресс не рисовать как 0% |
| Charts | Реальные данные, чистая линия, мягкая корректная area-fill, единицы, ограниченная история |
| Status | Компактная иконка + текст, семантический цвет; idle/unknown отделены от error |
| Empty/error/loading | Понятное состояние, причина при наличии, полезное следующее действие, без фиктивных данных |
| Toast | Короткое уведомление, не перекрывает критические элементы, ошибки доступны повторно |

## 5. Appearance — обязательная настройка для интерактивных приложений

В разделе «Общие / Оформление» по возможности предоставить:

1. Тема: системная / светлая / тёмная.
2. Акцент: пресеты и свой цвет (color picker + HEX).
3. Glass / Blur: переключатель, прозрачность карточек, доступные параметры эффекта.
4. Live preview: мини-карточка, кнопка, переключатель, progress bar и график в выбранной теме.
5. Сброс оформления без сброса остальных настроек.

Изменения применяются сразу и сохраняются в существующем механизме настроек приложения. Старые настройки мигрируют с безопасными default values. Не изменять учётные записи, подключения или бизнес-логику при смене темы.

## 6. Motion / Accessibility / Performance

- Микроанимации 120–240 ms, переходы страниц 180–300 ms, предпочтительно ease-out. Без вечных декоративных анимаций по умолчанию. Уважать reduced motion.
- Основной текст: контраст не менее 4.5:1; крупный текст и значимые границы/контролы — 3:1. Проверять итоговую композицию с прозрачностью, не только исходные токены.
- Не скрывать keyboard focus, не кодировать информацию только цветом. Touch target предпочтительно 44×44, desktop плотнее при необходимости.
- Не обрезать текст/значения; корректно поддерживать русские и английские подписи, длинные имена, DPI 100/125/150/200%.
- Не блокировать UI потоком опроса API; ограничивать буферы истории, repaint и число blur-слоёв. Не менять частоту опроса данных исключительно ради анимации.
- Сохранить реальные функции, состояние, локализацию и совместимость. Не добавлять зависимости и не менять инфраструктуру без необходимости и согласования.

## 7. Применение к продуктам

- m4proxy: glass dashboard, тарифы, статус подписки, серверы, модальные окна. Сохранить существующую бизнес-логику и характер бренда.
- M4Dash: мониторинг оборудования, Bento Grid, компактные графики, панель задач, живые Idle/Prefill/Decode. Декоративный blur не должен ухудшать мониторинг. На taskbar соблюдать ограничения нативного рендера и читаемости; не внедрять blur в системную панель насильно.
- CRMIUS: больше плотности, таблицы и фильтры, строгие формы. Glass только там, где он не мешает чтению данных.
- Fixdevice: доверие, читаемость услуг, CTA и mobile-first. Glass для акцентных блоков, а не ценой скорости и конверсии.
- Новые приложения: использовать тот же набор токенов и паттернов, адаптируя композицию под назначение.

## 8. Контракт для AI-агента / разработчика

Перед редизайном прочитай этот документ один раз. Изучи существующие настройки, UI и стек. Используй общий theme layer, переиспользуемые компоненты и семантические токены; не дублируй визуальные константы. Не переписывай функциональность ради дизайна. Не выдумывай API библиотек. Сначала реализуй один экран и проверь его, затем распространяй паттерн. Переход на другой framework не требуется.

Не копируй значения метрик из референсов. Проверяй runtime, а не только компиляцию. Не добавляй mock-данные в production. Если настоящий blur невозможен, сообщи причину и явно назови fallback. Неподтверждённое визуальное тестирование не считать выполненным.

Acceptance checklist:
- [ ] Все экраны используют единую тему и компоненты.
- [ ] Изменение акцента отражается на навигации, графиках, кнопках и контролах; статусы независимы.
- [ ] Тема/акцент/настройки glass сохраняются после рестарта.
- [ ] Dark, Light, System и solid fallback работают.
- [ ] Нет обрезания, горизонтального overflow, артефактов Mesh, нечитаемых элементов.
- [ ] Проверены узкое/широкое окно, DPI, клавиатура и локализация.
- [ ] Реальные данные и предыдущие функции сохранены.
- [ ] Есть реальные скриншоты до/после либо явно обозначено отсутствие визуальной проверки.
- [ ] Сборка и тесты успешны; список изменённых файлов и ограничения зафиксированы.

## 9. Версионирование

Этот файл — источник общих правил. Проектные исключения хранить в собственном DESIGN-OVERRIDES.md и обосновывать. При изменении общих паттернов обновлять версию и краткий changelog. Не помещать весь документ в глобальный AGENTS.md: хранить ссылку и читать стандарт только для UI/UX-задач. Для воспроизводимых релизов закреплять конкретную ревизию Gist.

Changelog: 1.0.0 — initial Obsidian Glass baseline.

## Cinematic hardware edition

Локальные иллюстрации оборудования находятся в `frontend/public/art/`. HardwareArt предпочитает новые HD PNG (`<kind>.png`), затем WebP (`<kind>.webp`) и существующий SVG (`<kind>.svg`). Для платы оба имени `board.png` и `motherboard.png` проверяются перед любым WebP. Фоновая волна остаётся SVG. Они декоративные, не описывают фактическую модель железа и не подменяют метрики. Компонент HardwareArt учитывает baseURL, акцентную палитру, светлую тему и адаптивность. Графики остаются привязаны к реальным данным; нет внешних CDN, WebGL или тяжёлых анимаций. При печати и reduced-transparency декоративные изображения скрываются.

Cinematic finish: мягкая оптическая кромка, компактная LLM-сводка, плавные графики через исходные точки без новых экстремумов. Растровые файлы, добавленные локально, необходимо отдельно закоммитить; SVG гарантируют резервное отображение.

Reference refinement: full-card clipping with per-image feathering, neutral glass edges and localized palette-dependent caustics, four independent desktop LLM areas (title, art, metrics, controls), collapsible alias summary. User raster files not modified.

### Tailwind CSS 4

Basic layout, sizing, spacing and typography are expressed as prefixed `tw:` utilities in Vue templates. Tailwind is integrated via `@tailwindcss/vite`. Preflight is intentionally omitted; unlayered existing CSS retains precedence for responsive overrides, optical glass, theme variables, hardware masks, native input pseudo-elements and SVG morphing. Existing semantic classes remain as styling hooks. Run `npm install`, `npm run typecheck`, `npm test` and `npm run build` in `frontend/` after updating dependencies.

### Startup animation
Nuxt's `app/spa-loading-template.html` provides an inline SVG wordmark and ECG pulse before the client bundle mounts. The outline uses stroke dash offset, gradient fill and a clipped light sweep, inspired by M4Proxy's Background3D startup wordmark. The loading rail is indeterminate, not a fake percent. A client plugin gives the first stroke pass up to one additional second on fast starts, skipped for reduced motion or hidden tabs. Nuxt owns removal at mount; there is no persistent overlay or API wait, and no replay on tab navigation. No autoplay sound, WebGL or extra assets.
Tailwind and its Vite plugin are required build dependencies. After pulling a dependency change, run `npm install --include=dev` in `frontend/`, then restart the existing Nuxt dev process. A missing package cannot be repaired by HMR.

### GSAP startup orchestration

The original inline SVG splash is handed off outside Nuxt's temporary loader wrapper and retained until the first route has rendered. GSAP animates the splash exit, header entrance (without any header markup or design changes), page heading, staggered cards, artwork, internal metrics, and real SVG charts. The first-frame setup is hidden behind the opaque splash. Animations use the existing layout and accent palette, with a shorter mobile stagger. No simulated counters, API waits, scroll hijacking, or recurring animation on ordinary navigation. Reduced-motion, background tabs, route interruption, HMR, input, and a bounded watchdog all restore the normal UI and remove the splash. Run npm install after pulling the new GSAP dependency.

### Route motion

After the first full-document intro, successful path changes animate the resolved page heading and top-level cards with a compact GSAP cascade. Artwork, content and real chart masks follow each card. Query-only changes do not replay the entrance. No header, splash, layout geometry or reactive metric values are changed. Reduced motion, hidden tabs, quick navigation, interaction, errors and HMR revert transient animation styles. No new dependencies.

### Daylight Glass

Light dashboard tokens are inherited from `main.content` under the light theme instead of relying on a scoped ancestor selector. This preserves the dark optical palette while giving sensor tiles, icons, pills, progress tracks, switches, chart strokes and controls a dedicated high-contrast light finish. Artwork is more softly feathered, with lower-opacity edge illumination. Header and layout geometry are unchanged.

### M4 Atmosphere

A single fixed viewport background replaces the old page-height-dependent ambient ribbon. `AmbientBackdrop.vue` keeps the original `public/art/ribbon.svg`, adds two custom silk-wave families, fine orbital curves and four feathered radial light volumes. All follow the active accent and glow slider, with softer light-theme and mobile values. The background does not animate with scroll or tab changes, has no pointer interactions, timers, WebGL or new packages, and is hidden for reduced transparency, forced colors and print. The existing `.ambient-ribbon` GSAP startup target is preserved; header markup, card geometry and hardware artwork are unchanged.

### Atmosphere scoped-selector fix

The light-mode vignette now consumes an inherited `--atmos-vignette-opacity` token instead of a mixed `:global()` descendant selector. Vue scoped CSS can discard the trailing selector after `:global(...)`, so the old rule set opacity to zero on the entire `.shell`. Both themes use the same fixed Atmosphere component again. Theme/accent persistence and startup choreography are retained.

### Obsidian Glass 2.0

Quiet optical rims, reduced secondary glow, clearer numeric typography and denser but readable technical labels. Both themes retain their own palette. Native selects are replaced by a generic typed M4Select with a teleported viewport-positioned listbox, keyboard navigation, typeahead, dismissal and selected-state indicators; existing value types, unavailable sensor choices and disabled fieldsets are preserved. No new dependencies or changes to agent API, header, startup timing or fixed background geometry. Mixed scoped global selectors are removed in favor of explicit global ancestor selectors or inherited tokens.

### Master Edition

The hero telemetry row and graph plot are compacted without changing the grid or hardware assets. Raster art uses a dark-only screen blend and feathered mask to remove black halos; daylight retains separate opacity and contrast. Progress tracks and switches share subdued theme tokens. Charts summarize finite measurements in the selected sample window (separate RX/TX rows) and no longer show a permanent interaction hint. A ResizeObserver measures the floating save bar for dynamic bottom space and root scroll padding; the fallback handles missing measurements. Header, backdrop, audio and animation plugins remain unchanged.

### Master Precision

Disk read/write speeds and network current rates use shared rate conversion with separated numeric/unit typography. Network charts keep the common-scale plot and range interaction, move RX/TX statistics into a dedicated accessible table, and use a neutral dashed TX line. Local LLM retains its horizontal summary and chip art, adds a bounded context percentage and a real context meter, and preserves token counts; unavailable context remains unknown. Alias summary shows the number of configured names for known sensors. The demo notice is more compact. Header and backdrop are untouched.

### Final Polish

CPU/GPU bitmap elements preserve their intrinsic aspect ratio in the existing art stage, with masks following the actual bitmap bounds instead of a letterboxed object-fit container. Disk rows no longer stretch to fill the network card height; the spare area contains total reported capacity and aggregate read/write speeds (MiB/s). A total is unknown if any required measurement is missing. Fan summary distinguishes measured running, stopped and unavailable sensors without fabricating RPM limits. Chart statistics, axis labels and LLM token count receive localized typography improvements. The header, background, grid, footer, audio and animation plugins remain unchanged.

### Release polish

RAM capacity sits under the usage value rather than over its illustration. Desktop disk rows distribute available space with bounded grid tracks and a fixed separation before totals; mobile retains natural sizing. Chart numbers share a cached locale formatter with at most one fractional digit; statistics reuse computed summaries. Board sensor text and LLM readout weights are tuned without changing controls or theme materials. CPU/GPU secondary text is slightly larger. Header alignment from the preceding commit remains intact. Full application browser and runtime performance checks are separate from static review.

### Obsidian Glass 1.0 — design freeze

The dashboard's layout, brand, theme and controls are frozen as the reference visual language. Wide displays receive a larger intrinsic artwork stage (unchanged masks) and measured binary read/write activity indicators; unavailable values remain distinct from zero. The document scrollbar follows the live accent and theme. Layout, LLM and settings reuse the quiet glass material and numerical weights, with narrow-screen touch targets and wrapping safeguards. A keyboard skip link and chart measurement announcements improve navigation. Selects attach global dismissal listeners only while open and scroll their list locally; chart pointer updates snap to real sample indices. GSAP retains the cascade for visible and nearby cards, avoiding hidden start states for distant offscreen content. No dependency or agent API changes. Actual frame rate, device behavior, and full application checks require running the application.
