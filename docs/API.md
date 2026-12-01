# M4Dash Web API v1 — договор между frontend и Rust

Источник точных типов: `frontend/app/utils/model.ts`. Не менять существующие структуры ядра ради web; реализовать DTO adapters. Не считать старые логи полной спецификацией backend. Фронтенд не должен обращаться к RustingStrata/LM Studio напрямую.

Все маршруты same-origin `/api/v1`, JSON UTF-8 кроме SSE. Никаких hardcoded remote URLs. На production 127.0.0.1, на предлагаемом порту 17856 (отдельно от Strata). При занятом порте выбрать допустимый свободный и открыть реальный адрес. Учитывать, что loopback Ubuntu не является loopback Windows.

| Method | Path | Response |
|---|---|---|
| GET | /session | `{ "csrf_token": "..." }` + локальная session cookie |
| GET | /status | `Status` (version, platform, hostname, architecture, uptime_s, capabilities, metric_options) |
| GET | /snapshot | `Snapshot` |
| GET | /settings | `{ "settings": Settings, "revision": "opaque" }` |
| PATCH | /settings | request `{settings: Settings, revision: string}` → тот же envelope с новой revision |
| GET | /events | SSE default message events: каждый `data:` содержит полный `Snapshot`, не delta |
| POST | /updates/check | `{}` → `{ "message": "..." }` (только если capabilities.updates) |

## Security

Сервер должен валидировать Host (фактические loopback host:port, не произвольный hostname), Origin для изменяющих запросов и SSE при его наличии, Fetch Metadata где доступно; deny cross-origin CORS; не принимать form POST. Локальная session cookie HttpOnly SameSite=Strict, привязанная к случайному токену агента; `/session` должен возвращать CSRF только авторизованному локальному браузеру. Bootstrap, если требуется, через одноразовый launch token, который Rust передаёт при открытии браузера и обменивает сервером на session cookie с redirect на чистый URL до загрузки SPA; не передавать долгоживущие секреты в query, логи, localStorage. `X-CSRF-Token` обязателен для PATCH/POST, frontend его отправляет. API доступен только локально. Ограничить body, размеры строк, количество групп и историю; не разрешать команды, произвольное чтение файлов, SSRF: валидировать адреса LLM, разрешить localhost по умолчанию, иные адреса только по существующей явно разрешённой политике. Никаких токенов inference в Settings DTO. Права на файлы настроек и helper drivers не ослаблять.

## Mapping

- Snapshot timestamp_ms — Unix milliseconds времени измерения, не секунды. Все неизвестные числовые значения `null`, никогда не заменять на 0. Значения должны быть finite JSON numbers.
- CPU/GPU/RAM usage_pct — 0..100, temperature_c — °C, capacity — bytes, frequency_mhz — MHz. RAM/GPU используются used_bytes/total_bytes; UI сам переводит в GiB. motherboard.sensors, fans, disks, networks — массивы (можно пустые). `id` стабильный между snapshots. Никаких `{}` в строках.
- Скорость дисков и сети — bytes/sec (НЕ MiB/sec, НЕ bits/sec). Конвертация и локализация на frontend. units per device.
- LLM: available, phase (idle/prefill/decode/loading/unknown), speed_tps — только текущая подтверждённая скорость фазы, иначе null. Исторические prefill_last_tps и decode_last_tps — только из завершённого запроса. Prefill TPS = (prompt_tokens - cached_tokens) / prefill_seconds, если семантика полей подтверждена. Decode TPS = completion_tokens/decode_seconds. Не интерпретировать live_tokens как TPS; использовать корректные дельты активного запроса, timestamps, phase и reset counters; idle не показывать скорость последней генерации как live. `context_total` из реального API, `context_used` только подтверждённое фактическое использование, не путать с накопленным prompt_tokens. Cache hit только при одинаковой области подсчёта cached/prompt; если неизвестен — null. Нет hardcoded 190464. History requests максимум 30 последних в DTO, stable id, timestamp_ms, null если неизвестно.
- Status.capabilities — реальные taskbar/autostart/updates booleans. `metric_options` — допустимые ключи существующих показателей и подписи. Для Windows использовать идентификаторы нативной конфигурации через однозначный adapter. Типовые ключи: cpu, gpu, ram, llm, motherboard, network:rx, network:tx, disk:<id>:read, disk:<id>:write, fan:<id>. Другие ключи разрешены, но preview показывает label + прочерк, пока frontend не умеет их форматировать. Не обещать полное соответствие preview без проверки.

## Settings

Все поля в `Settings` должны присутствовать в response. Сопоставить существующие Rust enum и поля. Примеры: `accent` #RRGGBB ↔ accent_color RGB, opacity ↔ surface_opacity (0.55..1), blur (0..32 px, только web) и glow (0..1) хранить отдельно от Desktop Acrylic/egui. Theme dark/light/system. font_size 8..24, column_spacing 0..100, group.width 40..600. `enabled` keys, aliases, units и groups сохраняются с нативными идентификаторами. `language` управляет нативной панелью (web UI RU). Не сбрасывать существующие значения и не переписывать неизвестные или неподдерживаемые поля конфигурации. PATCH применяется атомарно после проверки; revision защищает от потери изменений между браузерами. 409 при устаревшей revision; пользователь сохраняет draft, может отменить и перезагрузить. Возвращать полные нормализованные настройки после успешного сохранения. Изменения должны дойти до существующего taskbar и autostart handler без рестарта, кроме действий, которым он действительно нужен (сообщить явно).

## SSE / lifecycle

Публиковать уже собранный snapshot из общего ядра, не запускать polling per browser. Ограничить частоту 1–2 Hz для web; native interval отдельно. Tokio watch/latest-only или bounded broadcast; медленные клиенты не должны накапливать очередь. SSE default event `data: {json}\n\n` каждые 1–2 секунды даже в idle (фронт ждёт свежесть <=15 s). На отключении освобождать подписчика. Frontend ограничивает каждую серию до 90 значений, не рисует missing как 0; повторно подключается через 3s после ошибки. При отключении явно показывает устаревшие данные. `Cache-Control: no-store` для API и SSE; не буферизовать SSE. Session lifetime и renewal — согласовать с агентом.

## Assets

Serve index.html for `/`, `/layout`, `/llm`, `/settings`, включая trailing slash; проверять реальные `index.html` в output. Не подменять missing API или JS/CSS файлы index.html. MIME корректные. SPA route fallback только для HTML navigation. Запрет path traversal. Content-Security-Policy: self assets, connect-src self; предусмотреть допустимый Nuxt inline bootstrap и CSS variables (сначала проверить фактическую сборку, не ломать приложение CSP). Без CDN, без внешних запросов.
