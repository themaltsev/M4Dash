export type ThemeMode = "dark" | "light" | "system";
export type LanguageCode = "ru" | "en" | "pt-BR" | "fa" | "es" | "fr" | "it" | "zh-CN";
export type Phase = "idle" | "prefill" | "decode" | "loading" | "preparing" | "unloading" | "offline" | "no-model" | "unknown";
export type Metric = {
  id: string;
  name: string;
  value: number | null;
  unit: string;
};
export type Device = {
  id: string;
  name: string;
  detail?: string;
  usage_pct: number | null;
  temperature_c?: number | null;
  used_bytes?: number | null;
  total_bytes?: number | null;
  frequency_mhz?: number | null;
  threads?: number | null;
};
export type DiskPercentMode = "used" | "free";
export type Disk = {
  id: string;
  kind?: "local" | "network";
  detail?: string | null;
  name: string;
  detail?: string;
  total_bytes: number | null;
  used_bytes?: number | null;
  usage_pct?: number | null;
  read_bps: number | null;
  write_bps: number | null;
};
export type Network = {
  id: string;
  name: string;
  rx_bps: number | null;
  tx_bps: number | null;
};
export type Llm = {
  available: boolean;
  provider: string | null;
  model: string | null;
  phase: Phase;
  speed_tps: number | null;
  prefill_last_tps: number | null;
  decode_last_tps: number | null;
  progress_pct: number | null;
  context_used: number | null;
  context_total: number | null;
  prompt_tokens: number | null;
  completion_tokens: number | null;
  cached_tokens: number | null;
  vram_used_bytes: number | null;
  vram_total_bytes: number | null;
  device: string | null;
  backend: string | null;
  requests: {
    id: string;
    timestamp_ms: number;
    prompt_tokens: number | null;
    cached_tokens: number | null;
    completion_tokens: number | null;
    prefill_tps: number | null;
    decode_tps: number | null;
  }[];
};
export type Snapshot = {
  timestamp_ms: number;
  cpu: Device | null;
  gpu: Device | null;
  ram: Device | null;
  motherboard: { name: string; sensors: Metric[] } | null;
  fans: Metric[];
  disks: Disk[];
  networks: Network[];
  llm: Llm | null;
  sensor_provider_error?: string | null;
};
export type Status = {
  version: string;
  platform: string;
  hostname: string;
  architecture: string;
  uptime_s: number | null;
  capabilities: { taskbar: boolean; autostart: boolean; updates: boolean };
  metric_options: { id: string; label: string }[];
  translations?: Partial<Record<LanguageCode, Record<string, string>>>;
};
export type Group = {
  id: string;
  name: string;
  top: string;
  bottom: string;
  width: number;
};
export type Settings = {
  theme: ThemeMode;
  accent: string;
  opacity: number;
  blur: number;
  glow: number;
  language: LanguageCode;
  refresh_ms: number;
  show_taskbar: boolean;
  autostart: boolean;
  check_updates_on_start: boolean;
  font_family: string;
  font_size: number;
  text_color: string;
  column_spacing: number;
  taskbar_right_margin: number;
  groups: Group[];
  enabled: Record<string, boolean>;
  aliases: Record<string, string>;
  units: Record<string, "MB/s" | "Mbit/s">;
  disk_percent_modes?: Record<string, DiskPercentMode>;
  custom_fonts: Record<string, string>;
  llm_provider: "automatic" | "rustingstrata" | "lmstudio" | "llamacpp" | "ollama";
  llm_api: string;
  strata_api: string;
  llama_cpp_api: string;
  ollama_api: string;
  lms_path: string;
};
/** Individual motherboard sensors follow the native widget's opt-in default. */
export function boardSensorSelected(settings: Settings, id: string): boolean {
  return settings.enabled[id] === true;
}
export function boardSensorAvailable(settings: Settings, id: string): boolean {
  return settings.enabled.motherboard !== false && boardSensorSelected(settings, id);
}
/** Merge live board sensors into the taskbar editor, without duplicating status options. */
export function taskbarMetricOptions(settings: Settings, status: Status | null | undefined, snapshot: Snapshot) {
  const board = snapshot.motherboard?.sensors ?? [];
  const boardIds = new Set(board.map(m => m.id));
  const options = new Map<string, string>();
  for (const m of status?.metric_options ?? []) {
    if (!m.id || boardIds.has(m.id) || settings.enabled[m.id] === false) continue;
    if (m.id.startsWith("network:")) {
      options.set(m.id, m.label);
      continue;
    }
    if (m.id.startsWith("disk:")) {
      const metric = m.id.slice("disk:".length);
      const separator = metric.lastIndexOf(":");
      const diskId = separator >= 0 ? metric.slice(0, separator) : metric;
      const direction = separator >= 0 ? metric.slice(separator + 1) : "";
      const alias = settings.aliases[diskId]?.trim();
      const suffix = direction === "rw" ? "Чтение / запись" : direction === "read" ? "Чтение" : direction === "write" ? "Запись" : "";
      options.set(m.id, alias ? `${alias}${suffix ? ` · ${suffix}` : ""}` : m.label);
      continue;
    }
    options.set(m.id, settings.aliases[m.id]?.trim() || m.label);
  }
  for (const m of board) {
    if (boardSensorAvailable(settings, m.id)) options.set(m.id, settings.aliases[m.id] || m.name);
  }
  return [{ id: "", label: "Не выбрано" }, ...Array.from(options, ([id, label]) => ({ id, label }))];
}
export const presets = [
  { name: "Amber", hex: "#FF8A00" },
  { name: "Blue", hex: "#438EFF" },
  { name: "Violet", hex: "#956BFF" },
  { name: "Emerald", hex: "#25C98A" },
  { name: "Cyan", hex: "#22B8CF" },
  { name: "Rose", hex: "#F45D85" },
];
export const appearance = {
  theme: "dark" as ThemeMode,
  accent: "#FF8A00",
  opacity: 0.72,
  blur: 20,
  glow: 0.65,
};
export function defaults(): Settings {
  return {
    ...appearance,
    language: "ru",
    refresh_ms: 500,
    show_taskbar: true,
    autostart: false,
    check_updates_on_start: true,
    font_family: "Segoe UI",
    font_size: 12,
    text_color: "#EBEBEB",
    column_spacing: 20,
    taskbar_right_margin: 100,
    groups: [],
    enabled: {},
    aliases: {},
    units: {},
    disk_percent_modes: {},
    custom_fonts: {},
    llm_provider: "automatic",
    llm_api: "http://127.0.0.1:1234",
    strata_api: "",
    llama_cpp_api: "http://127.0.0.1:8080",
    ollama_api: "http://127.0.0.1:11434",
    lms_path: "",
  };
}
export const emptySnapshot = (): Snapshot => ({
  timestamp_ms: 0,
  cpu: null,
  gpu: null,
  ram: null,
  motherboard: null,
  fans: [],
  disks: [],
  networks: [],
  llm: null,
});
export const finite = (v: unknown): v is number =>
  typeof v === "number" && Number.isFinite(v);
export const fmt = (v: unknown, digits = 0) =>
  finite(v)
    ? v.toLocaleString("ru-RU", {
        maximumFractionDigits: digits,
        minimumFractionDigits: digits,
      })
    : "—";
export const quantity = (v: unknown, unit: string, digits = 0) =>
  finite(v) ? `${fmt(v, digits)} ${unit}` : "—";
export const gib = (v: unknown) =>
  finite(v) ? quantity(v / 1073741824, "ГиБ", 1) : "—";
/** Totals remain unknown when even one contributing measurement is unavailable. */
export function sumMeasured(values: readonly (number | null | undefined)[]): number | null {
  if (!values.length || !values.every(v => finite(v) && v >= 0)) return null;
  const total = values.reduce<number>((sum, value) => sum + (value ?? 0), 0);
  return finite(total) ? total : null;
}
export function summarizeDisks(disks: readonly Disk[]) {
  return {
    capacity: sumMeasured(disks.map(d => d.total_bytes)),
    read: sumMeasured(disks.map(d => d.read_bps)),
    write: sumMeasured(disks.map(d => d.write_bps)),
  };
}
export function summarizeFans(fans: readonly Metric[]) {
  let running = 0, stopped = 0, unknown = 0;
  for (const fan of fans) {
    if (!finite(fan.value) || fan.value < 0) unknown++;
    else if (fan.value === 0) stopped++;
    else running++;
  }
  return { running, stopped, unknown };
}

export function rateValue(v: unknown, unit = "MB/s"): number | null {
  if (!finite(v)) return null;
  if (unit === "Mbit/s") return (v * 8) / 1e6;
  if (unit === "MiB/s") return v / 1048576; // Read old stored values; the selector no longer offers MiB/s.
  return v / 1e6;
}
export function diskUsagePct(disk: Disk): number | null {
  const { used_bytes: used, total_bytes: total } = disk;
  return finite(used) && finite(total) && total > 0 && used >= 0 && used <= total
    ? used * 100 / total : null;
}
export function diskDisplayPct(disk: Disk, mode: DiskPercentMode = "used"): number | null {
  const used = diskUsagePct(disk);
  return used === null ? null : mode === "free" ? 100 - used : used;
}
export function diskTaskbarText(disk: Disk, name: string, unit = "MB/s", mode: DiskPercentMode = "used"): string {
  const fill = diskDisplayPct(disk, mode);
  const number = (v: number | null) => finite(v) ? v.toFixed(2) : "—";
  return `${name} ${fill === null ? "—" : Math.round(fill)}% R:${number(rateValue(disk.read_bps, unit))} / W:${number(rateValue(disk.write_bps, unit))} ${unit}`;
}
export function rate(v: unknown, unit = "MB/s") {
  return quantity(rateValue(v, unit), unit, 2);
}
export function clamp(v: number, min: number, max: number) {
  return Math.max(min, Math.min(max, v));
}
export function validHex(v: string) {
  return /^#[0-9a-f]{6}$/i.test(v);
}
// Adapt the warm metallic logo to the selected accent without altering its bitmap.
export function accentLogoFilter(hex: string) {
  const color = validHex(hex) ? hex : "#FF8A00";
  const [r, g, b] = [1, 3, 5].map(i => parseInt(color.slice(i, i + 2), 16) / 255);
  const hi = Math.max(r!, g!, b!), lo = Math.min(r!, g!, b!), delta = hi - lo;
  if (delta === 0) return "grayscale(1)";
  const hue = 60 * (hi === r ? ((g! - b!) / delta + 6) % 6 : hi === g ? (b! - r!) / delta + 2 : (r! - g!) / delta + 4);
  const shift = Math.round((hue - 60 * 138 / 255) * 100) / 100;
  const saturation = Math.round(delta / hi * 1000) / 1000;
  return `hue-rotate(${shift}deg) saturate(${saturation})`;
}
export function onAccent(hex: string) {
  const [r, g, b] = [1, 3, 5]
    .map((i) => parseInt(hex.slice(i, i + 2), 16) / 255)
    .map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r! + 0.7152 * g! + 0.0722 * b! > 0.179
    ? "#111014"
    : "#FFFFFF";
}
export function pushHistory(history: number[], value: unknown, max = 90) {
  return finite(value) ? [...history.slice(-(max - 1)), value] : history;
}
export function chartPoints(
  values: number[],
  min = 0,
  max = 100,
  width = 320,
  height = 64,
) {
  const clean = values.filter(finite);
  if (clean.length < 2) return "";
  const span = Math.max(max - min, 1e-6);
  return clean
    .map(
      (v, i) =>
        `${((i * width) / (clean.length - 1)).toFixed(2)},${(height - 3 - clamp((v - min) / span, 0, 1) * (height - 6)).toFixed(2)}`,
    )
    .join(" ");
}
/** Bounded cubic segments through the actual samples, with no extra extrema. */
export function smoothChartPath(points: string): string {
  if (!points) return "";
  const pairs = points.split(" ").map((p) => p.split(",").map(Number));
  if (pairs.length < 2 || pairs.some((p) => p.length !== 2 || !p.every(Number.isFinite))) return "";
  const first = pairs[0]!;
  return pairs.slice(1).reduce((path, point, i) => {
    const prev = pairs[i]!;
    const mid = (prev[0]! + point[0]!) / 2;
    return path + ` C${mid},${prev[1]} ${mid},${point[1]} ${point[0]},${point[1]}`;
  }, `M${first[0]},${first[1]}`);
}
export function phaseLabel(p: Phase | undefined, language: LanguageCode = "ru") {
  const labels: Record<LanguageCode, Record<Phase, string>> = {
    ru: { idle: "Ожидание", prefill: "Обработка запроса", decode: "Генерация", loading: "Загрузка модели", preparing: "Подготовка", unloading: "Выгрузка модели", offline: "Сервер офлайн", "no-model": "Модель не загружена", unknown: "Статус неизвестен" },
    en: { idle: "Waiting", prefill: "Prefill", decode: "Generating", loading: "Loading model", preparing: "Preparing", unloading: "Unloading model", offline: "Server offline", "no-model": "No model loaded", unknown: "Unknown status" },
    "pt-BR": { idle: "Aguardando", prefill: "Prefill", decode: "Gerando", loading: "Carregando modelo", preparing: "Preparando", unloading: "Descarregando modelo", offline: "Servidor offline", "no-model": "Nenhum modelo carregado", unknown: "Status desconhecido" },
    fa: { idle: "در انتظار", prefill: "پیش‌پردازش", decode: "در حال تولید", loading: "بارگذاری مدل", preparing: "آماده‌سازی", unloading: "تخلیه مدل", offline: "سرور آفلاین", "no-model": "مدلی بارگذاری نشده", unknown: "وضعیت نامشخص" },
    es: { idle: "En espera", prefill: "Prefill", decode: "Generando", loading: "Cargando modelo", preparing: "Preparando", unloading: "Descargando modelo", offline: "Servidor desconectado", "no-model": "No hay modelo cargado", unknown: "Estado desconocido" },
    fr: { idle: "En attente", prefill: "Préremplissage", decode: "Génération", loading: "Chargement du modèle", preparing: "Préparation", unloading: "Déchargement du modèle", offline: "Serveur hors ligne", "no-model": "Aucun modèle chargé", unknown: "État inconnu" },
    it: { idle: "In attesa", prefill: "Prefill", decode: "Generazione", loading: "Caricamento modello", preparing: "Preparazione", unloading: "Scaricamento modello", offline: "Server offline", "no-model": "Nessun modello caricato", unknown: "Stato sconosciuto" },
    "zh-CN": { idle: "等待", prefill: "提示词预处理", decode: "生成中", loading: "正在加载模型", preparing: "准备中", unloading: "正在卸载模型", offline: "服务器离线", "no-model": "未加载模型", unknown: "状态未知" },
  };
  return (
    labels[language][p ?? "unknown"]
  );
}
export function move<T>(items: T[], from: number, to: number) {
  const a = [...items];
  if (from < 0 || from >= a.length || to < 0 || to >= a.length) return a;
  const item = a.splice(from, 1)[0]!;
  a.splice(to, 0, item);
  return a;
}
export function parseSnapshot(v: unknown): Snapshot {
  if (!v || typeof v !== "object") throw Error("Некорректный snapshot");
  const s = v as Snapshot;
  if (
    !finite(s.timestamp_ms) ||
    !Array.isArray(s.fans) ||
    !Array.isArray(s.disks) ||
    !Array.isArray(s.networks)
  )
    throw Error("Несовместимый формат snapshot");
  return s;
}
