import {
  defaults,
  finite,
  emptySnapshot,
  parseSnapshot,
  pushHistory,
  type Snapshot,
  type Settings,
  type Status,
} from "~/utils/model";
import { demoSettings, demoSnapshot, demoStatus } from "~/utils/demo";
type Connection = "connecting" | "live" | "offline" | "demo";
type Session = { csrf_token: string };
export type UpdateState =
  | { state: "idle" | "checking" | "up_to_date" | "error" }
  | { state: "available" | "downloaded" | "installing"; version: string }
  | { state: "downloading"; version: string; progress_pct?: number | null };
let updatePoller: ReturnType<typeof setInterval> | null = null;
export function useDash() {
  const status = useState<Status | null>("dash-status", () => null);
  const snapshot = useState<Snapshot>("dash-snapshot", emptySnapshot);
  const settings = useState<Settings>("dash-settings", defaults);
  const saved = useState<Settings>("dash-saved", defaults);
  const revision = useState<string | null>("dash-revision", () => null);
  const connection = useState<Connection>(
    "dash-connection",
    () => "connecting",
  );
  const error = useState("dash-error", () => "");
  const notice = useState("dash-notice", () => "");
  const cPush = useCPush();
  const soundsForReset = useUiSounds();
  const pending = useState("dash-pending", () => false);
  const saveQueued = useState("dash-save-queued", () => false);
  const ready = useState("dash-ready", () => false);
  const demo = useState("dash-demo", () => false);
  const history = useState<Record<string, number[]>>(
    "dash-history",
    () => ({}),
  );
  const historyTimes = useState<Record<string, number[]>>("dash-history-times", () => ({}));
  const csrf = useState("dash-csrf", () => "");
  const updateState = useState<UpdateState>("dash-update-state", () => ({ state: "idle" }));
  const dirty = computed(
    () => JSON.stringify(settings.value) !== JSON.stringify(saved.value),
  );
  const canEdit = computed(
    () => ready.value && (connection.value === "live" || demo.value),
  );
  const clone = (s: Settings): Settings =>
    JSON.parse(JSON.stringify(s)) as Settings;
  function receive(s: Snapshot) {
    if (s.timestamp_ms < snapshot.value.timestamp_ms) return;
    const repeated = s.timestamp_ms === snapshot.value.timestamp_ms;
    snapshot.value = s;
    if (repeated) return;
    const series: Record<string, number | null | undefined> = {
      cpu: s.cpu?.usage_pct,
      gpu: s.gpu?.usage_pct,
      ram: s.ram?.usage_pct,
      llm:
        s.llm?.phase === "prefill" || s.llm?.phase === "decode"
          ? s.llm.speed_tps
          : null,
    };
    for (const n of s.networks) {
      series[`${n.id}:rx`] = n.rx_bps;
      series[`${n.id}:tx`] = n.tx_bps;
    }
    const diskTotal = (key: "read_bps" | "write_bps") =>
      s.disks.length > 0 && s.disks.every(disk => finite(disk[key]))
        ? s.disks.reduce((sum, disk) => sum + (disk[key] ?? 0), 0)
        : null;
    series["disk:total:read"] = diskTotal("read_bps");
    series["disk:total:write"] = diskTotal("write_bps");
    const networkTotal = (key: "rx_bps" | "tx_bps") =>
      s.networks.length > 0 && s.networks.every((network) => finite(network[key]))
        ? s.networks.reduce((sum, network) => sum + (network[key] ?? 0), 0)
        : null;
    series["network:total:rx"] = networkTotal("rx_bps");
    series["network:total:tx"] = networkTotal("tx_bps");
    const next: Record<string, number[]> = {};
    const nextTimes: Record<string, number[]> = {};
    for (const [k, v] of Object.entries(series)) {
      next[k] = pushHistory(history.value[k] ?? [], v);
      nextTimes[k] = finite(v) ? pushHistory(historyTimes.value[k] ?? [], s.timestamp_ms) : (historyTimes.value[k] ?? []);
    }
    history.value = next;
    historyTimes.value = nextTimes;
  }
  async function request<T>(
    path: string,
    options: RequestInit = {},
  ): Promise<T> {
    const res = await fetch(`/api/v1${path}`, {
      ...options,
      credentials: "same-origin",
      cache: "no-store",
      headers: {
        Accept: "application/json",
        ...(options.body ? { "Content-Type": "application/json" } : {}),
        ...(options.method && options.method !== "GET"
          ? { "X-CSRF-Token": csrf.value }
          : {}),
        ...options.headers,
      },
      signal: options.signal ?? AbortSignal.timeout(10000),
    });
    if (!res.ok) throw Error(`API ${res.status}: ${path}`);
    if (!res.headers.get("content-type")?.includes("application/json"))
      throw Error("Ожидался JSON от Rust API");
    return (await res.json()) as T;
  }
  async function load() {
    const session = await request<Session>("/session");
    if (!session.csrf_token) throw Error("Нет локального CSRF-токена");
    csrf.value = session.csrf_token;
    const [st, config, snap, update] = await Promise.all([
      request<Status>("/status"),
      request<{ settings: Settings; revision: string }>("/settings"),
      request<Snapshot>("/snapshot"),
      request<UpdateState>("/updates/status"),
    ]);
    if (
      !config.revision ||
      !config.settings ||
      !Array.isArray(config.settings.groups)
    )
      throw Error("Несовместимая схема настроек");
    status.value = st;
    if (!dirty.value || !ready.value) {
      settings.value = clone(config.settings);
      saved.value = clone(config.settings);
      revision.value = config.revision;
    }
    receive(parseSnapshot(snap));
    updateState.value = update;
    if (import.meta.client && !updatePoller) {
      updatePoller = setInterval(async () => {
        if (!["checking", "downloading"].includes(updateState.value.state)) return;
        try { updateState.value = await request<UpdateState>("/updates/status"); } catch { /* transient poll failure */ }
      }, 1000);
    }
    ready.value = true;
    connection.value = "live";
    error.value = "";
  }
  async function save(options: { quiet?: boolean } = {}) {
    if (!canEdit.value || !dirty.value) return;
    if (pending.value) {
      saveQueued.value = true;
      return;
    }
    pending.value = true;
    error.value = "";
    if (!options.quiet) notice.value = "";
    try {
      do {
        saveQueued.value = false;
        const outgoing = clone(settings.value);
        if (demo.value) {
          saved.value = clone(outgoing);
          if (!options.quiet) {
            notice.value = "Демо: изменения сохранены в памяти страницы";
            cPush.show({ title: "Настройки сохранены", text: "Демо · изменения сохранены в памяти страницы.", tone: "success" });
          }
          break;
        }
        if (
          !/^#[0-9a-f]{6}$/i.test(outgoing.accent) ||
          !/^#[0-9a-f]{6}$/i.test(outgoing.text_color) ||
          outgoing.groups.some(
            (g) => !Number.isFinite(g.width) || g.width < 40 || g.width > 600,
          )
        )
          throw Error("Проверьте HEX-цвета и ширину групп (40–600 px)");
        const result = await request<{ settings: Settings; revision: string }>(
          "/settings",
          {
            method: "PATCH",
            body: JSON.stringify({
              settings: outgoing,
              revision: revision.value,
            }),
          },
        );
        if (!result.revision || !result.settings)
          throw Error("Некорректный ответ сохранения");
        if (JSON.stringify(settings.value) === JSON.stringify(outgoing))
          settings.value = clone(result.settings);
        saved.value = clone(result.settings);
        revision.value = result.revision;
        if (!options.quiet) {
          notice.value = "Настройки сохранены и применены";
          cPush.show({ title: "Настройки сохранены", text: "Изменения применены.", tone: "success" });
        }
      } while (saveQueued.value || JSON.stringify(settings.value) !== JSON.stringify(saved.value));
    } catch (e) {
      error.value = e instanceof Error ? e.message : String(e);
      cPush.show({ title: "Не удалось сохранить", text: error.value, tone: "error" });
    } finally {
      pending.value = false;
      saveQueued.value = false;
    }
  }
  async function uploadFont(file: File): Promise<string> {
    if (!canEdit.value || demo.value) throw Error("Добавление шрифта доступно в подключённом приложении");
    const localSettings = clone(settings.value);
    const result = await request<{ family: string; settings: Settings; revision: string }>(
      `/fonts?filename=${encodeURIComponent(file.name)}`,
      {
        method: "POST",
        body: file,
        headers: { "Content-Type": "application/octet-stream" },
      },
    );
    if (!result.family || !result.settings || !result.revision)
      throw Error("Некорректный ответ загрузки шрифта");
    saved.value = clone(result.settings);
    settings.value = { ...result.settings, ...localSettings, custom_fonts: result.settings.custom_fonts };
    revision.value = result.revision;
    return result.family;
  }
  function reset() {
    settings.value = clone(saved.value);
    notice.value = "Изменения отменены";
    cPush.show({ title: "Изменения отменены", text: "Восстановлены сохранённые настройки.", tone: "none" });
    soundsForReset.play("toggle");
  }
  async function waitForUpdateCheck(): Promise<UpdateState> {
    const deadline = Date.now() + 20000;
    let state = await request<UpdateState>("/updates/status");
    while (state.state === "checking" && Date.now() < deadline) {
      await new Promise((resolve) => setTimeout(resolve, 400));
      state = await request<UpdateState>("/updates/status");
    }
    return state;
  }
  async function checkUpdates() {
    if (!canEdit.value || demo.value || !status.value?.capabilities.updates)
      return;
    try {
      error.value = "";
      updateState.value = { state: "checking" };
      await request<{ message: string }>("/updates/check", {
        method: "POST",
        body: "{}",
      });
      const state = await waitForUpdateCheck();
      updateState.value = state;
      if (state.state === "up_to_date") {
        notice.value = "Обновлений не найдено";
        cPush.show({ title: "Обновлений не найдено", text: "Установлена последняя версия M4Dash.", tone: "success" });
      } else if (state.state === "available" || state.state === "downloading") {
        notice.value = `Найдена версия ${state.version}; скачиваем установщик`;
        cPush.show({ title: "Обновление найдено", text: `Версия ${state.version} найдена и скачивается.`, tone: "success" });
      } else if (state.state === "downloaded") {
        notice.value = `Версия ${state.version} скачана`;
        cPush.show({ title: "Обновление найдено", text: `Версия ${state.version} уже скачана. Можно перезапустить приложение и установить её.`, tone: "success" });
      } else if (state.state === "checking") {
        cPush.show({ title: "Проверка обновлений", text: "Проверка ещё выполняется. Результат появится автоматически.", tone: "none" });
      } else {
        throw Error("Сервис не смог проверить наличие обновления");
      }
    } catch (e) {
      error.value = String(e);
      cPush.show({ title: "Ошибка проверки обновлений", text: error.value, tone: "error" });
    }
  }
  async function restartAndUpdate() {
    if (!canEdit.value || demo.value || updateState.value.state !== "downloaded") return;
    try {
      updateState.value = { state: "installing", version: updateState.value.version };
      await request<{ message: string }>("/updates/restart", { method: "POST", body: "{}" });
    } catch (e) {
      error.value = e instanceof Error ? e.message : String(e);
      updateState.value = await request<UpdateState>("/updates/status").catch(() => ({ state: "error" }));
      cPush.show({ title: "Не удалось запустить обновление", text: error.value, tone: "error" });
    }
  }
  return {
    status,
    snapshot,
    settings,
    saved,
    revision,
    connection,
    error,
    notice,
    pending,
    ready,
    demo,
    history,
    historyTimes,
    dirty,
    canEdit,
    receive,
    load,
    save,
    uploadFont,
    reset,
    checkUpdates,
    updateState,
    restartAndUpdate,
  };
}
