<script setup lang="ts">
import { fmt, gib, finite, phaseLabel } from "~/utils/model";
const d = useDash(),
  c = d.settings,
  l = computed(() => d.snapshot.value.llm);
const providerOptions = [
  {value:"automatic",label:"Автоопределение"},
  {value:"rustingstrata",label:"RustingStrata"},
  {value:"lmstudio",label:"LM Studio"},
] as const;
const activeProvider = computed(() => l.value?.provider ?? (c.value.llm_provider === "rustingstrata" ? "RustingStrata" : c.value.llm_provider === "lmstudio" ? "LM Studio" : "Автоопределение"));
const activeEndpoint = computed(() => l.value?.provider === "RustingStrata"
  ? c.value.strata_api
  : l.value?.provider === "LM Studio"
    ? c.value.llm_api
    : c.value.llm_provider === "rustingstrata" ? c.value.strata_api : c.value.llm_api);
const vramPct = computed(() =>
  finite(l.value?.vram_used_bytes) &&
  finite(l.value?.vram_total_bytes) &&
  l.value.vram_total_bytes > 0
    ? (l.value.vram_used_bytes / l.value.vram_total_bytes) * 100
    : null,
);
const live = computed(() =>
  l.value?.phase === "prefill" || l.value?.phase === "decode"
    ? l.value.speed_tps
    : l.value?.phase === "preparing" ? l.value.speed_tps ?? l.value.prefill_last_tps
    : l.value?.phase === "idle" ? 0
    : null,
);
const liveIsEstimate = computed(() => l.value?.phase === "preparing" && l.value.speed_tps == null && l.value.prefill_last_tps != null);
const rows = computed(() =>
  [...(l.value?.requests ?? [])]
    .sort((a, b) => b.timestamp_ms - a.timestamp_ms)
    .slice(0, 30),
);
const hiddenRequestIds = ref<string[]>([]);
const visibleRows = computed(() => rows.value.filter(row => !hiddenRequestIds.value.includes(row.id)));
const cPush = useCPush();
async function copyHistory() {
  const header = ["Time", "Prompt tokens", "Cached tokens", "Output tokens", "Prefill t/s", "Decode t/s"];
  const lines = visibleRows.value.map(row => [
    new Date(row.timestamp_ms).toISOString(),
    row.prompt_tokens ?? "",
    row.cached_tokens ?? "",
    row.completion_tokens ?? "",
    row.prefill_tps ?? "",
    row.decode_tps ?? "",
  ].join("\t"));
  try {
    await navigator.clipboard.writeText([header.join("\t"), ...lines].join("\n"));
    cPush.show({ title: "История скопирована", text: `${visibleRows.value.length} записей скопировано в буфер обмена.`, tone: "success" });
  } catch (error) {
    cPush.show({ title: "Не удалось скопировать", text: error instanceof Error ? error.message : String(error), tone: "error" });
  }
}
function clearHistory() {
  hiddenRequestIds.value = rows.value.map(row => row.id);
  cPush.show({ title: "История очищена", text: "Скрыты текущие записи M4Dash; новые запросы появятся здесь.", tone: "none" });
}
</script>
<template>
  <div class="page-heading tw:flex tw:items-end tw:justify-between tw:gap-[20px] tw:mb-[24px]">
    <div>
      <div class="eyebrow tw:text-[10px] tw:tracking-[2px] tw:text-[color:var(--muted)] tw:font-bold tw:flex tw:items-center tw:gap-[8px] tw:mb-[8px]"><span /> LOCAL INTELLIGENCE</div>
      <h1>Мониторинг <span class="accent-text">LLM</span></h1>
      <p>
        Фазы inference, скорость токенизации и генерации, использование
        фаз inference и доступность подключённого локального API.
      </p>
    </div>
    <span
      class="state"
      :class="
        d.demo.value ? 'demo' : l?.available && d.connection.value !== 'offline' ? 'live' : 'offline'
      "
      ><i />{{
        d.demo.value
          ? "Демо-провайдер"
          : d.connection.value === "offline"
          ? "Данные устарели"
          : l?.available
            ? "Провайдер подключён"
            : "Провайдер недоступен"
      }}</span
    >
  </div>
  <div class="bento tw:grid tw:grid-cols-12 tw:gap-[16px] tw:items-stretch">
    <GlassCard
      class="span-12 llm-hero tw:[grid-column:span_12]"
      title="Активная модель"
      icon="brain"
      art="llm"
      :subtitle="
        [l?.provider, l?.device, l?.backend].filter(Boolean).join(' · ') ||
        'Нет подключения'
      "
      ><template #action
        ><span class="phase" :data-phase="l?.phase ?? 'unknown'"
          ><i />{{ phaseLabel(l?.phase) }}</span
        ></template
      >
      <h2 class="model-name tw:text-[length:clamp(20px,2.5vw,28px)] tw:tracking-[-.6px] tw:[overflow-wrap:anywhere] tw:leading-[1.2] tw:mb-[36px]">{{ l?.model ?? "Модель не обнаружена" }}</h2>
      <div class="llm-stats tw:grid tw:grid-cols-3 tw:gap-[12px]">
        <div>
          <small>{{ liveIsEstimate ? "Оценка по последнему Prefill" : `Текущая скорость · ${phaseLabel(l?.phase)}` }}</small
          ><strong class="live-number"><MetricValue :value="live" unit="t/s" :digits="1" /></strong>
        </div>
        <div>
          <small>Последний Prefill</small
          ><strong><MetricValue :value="l?.prefill_last_tps" unit="t/s" :digits="1" /></strong
          ><small>Последний запрос</small>
        </div>
        <div>
          <small>Последний Decode</small
          ><strong><MetricValue :value="l?.decode_last_tps" unit="t/s" :digits="1" /></strong
          ><small>Последний запрос</small>
        </div>
      </div>
      <ProgressBar
        v-if="l?.phase === 'prefill' && finite(l.progress_pct)"
        :value="l.progress_pct"
        label="Прогресс prefill" /><Sparkline
        :values="d.history.value.llm ?? []" :times="d.historyTimes.value.llm ?? []" unit="t/s"
        :max="Math.max(1, ...(d.history.value.llm ?? []))"
        label="История активной скорости LLM, t/s"
    /></GlassCard>
    <GlassCard class="span-6 tw:[grid-column:span_6]" title="Подключение API" icon="network"
      :subtitle="activeEndpoint || 'Адрес API не задан'">
      <div class="metric-body tw:flex tw:items-center tw:justify-between tw:gap-[12px] tw:[margin:0_0_13px]">
        <div class="provider-name tw:flex tw:items-baseline tw:gap-[5px]"><small class="muted">Активный провайдер:</small><strong>{{ activeProvider }}</strong></div>
        <span class="state" :class="d.demo.value ? 'demo' : l?.available ? 'live' : 'offline'"><i />{{ d.demo.value ? 'Демо' : l?.available ? 'API отвечает' : 'Нет ответа от API' }}</span>
      </div>
      <p class="muted">{{ l?.available ? 'Данные поступают от локального LLM-провайдера.' : 'Проверьте адрес и доступность локального сервера в настройках ниже.' }}</p>
    </GlassCard>
    <GlassCard class="span-6 tw:[grid-column:span_6]" title="Видеопамять" icon="gpu"
      ><div class="metric-body tw:flex tw:items-end tw:justify-between tw:gap-[12px] tw:[margin:0_0_13px]">
        <div class="big-number tw:text-[40px] tw:leading-[1.15] tw:tracking-[-1.4px] tw:font-bold tw:text-[color:var(--text)]"><MetricValue :value="vramPct" unit="%" :digits="1" /></div>
        <div class="metric-details tw:grid tw:gap-[4px] tw:text-[color:var(--secondary)] tw:text-[12px] tw:text-right tw:max-w-[60%] tw:[overflow-wrap:anywhere]">
          {{ gib(l?.vram_used_bytes) }} / {{ gib(l?.vram_total_bytes) }}
        </div>
      </div>
      <ProgressBar :value="vramPct" />
      <p class="muted">
        {{ l?.device ?? "Нет сведений об устройстве" }} ·
        {{ l?.backend ?? "—" }}
      </p></GlassCard
    >
    <GlassCard
      class="span-12 tw:[grid-column:span_12]"
      title="Провайдер LLM"
      icon="settings"
      subtitle="Автоматический режим: RustingStrata → LM Studio"
      ><fieldset :disabled="!d.canEdit.value">
        <SettingRow label="Режим провайдера"
          ><M4Select v-model="c.llm_provider" :options="providerOptions" label="Провайдер LLM" /></SettingRow
        >
        <div class="provider-grid tw:grid tw:grid-cols-2 tw:gap-[16px] tw:mt-[16px]" :class="{ 'provider-grid-single': c.llm_provider !== 'automatic' }">
          <div v-if="c.llm_provider !== 'rustingstrata'" class="subcard tw:rounded-[14px] tw:p-[17px] tw:min-w-0">
            <h3>LM Studio</h3>
            <label
              >Адрес API<input
                v-model="c.llm_api"
                type="url"
                placeholder="http://127.0.0.1:1234" /></label
            >
            <p class="muted">LMS CLI определяется автоматически для расширенной локальной телеметрии.</p>
          </div>
          <div v-if="c.llm_provider !== 'lmstudio'" class="subcard tw:rounded-[14px] tw:p-[17px] tw:min-w-0">
            <h3>RustingStrata</h3>
            <label
              >Адрес API<input
                v-model="c.strata_api"
                type="url"
                placeholder="Адрес сервера на текущей машине"
            /></label>
            <p class="muted">
              Используется адрес из настроек Rust-агента. Frontend напрямую к
              inference API не подключается.
            </p>
          </div>
        </div>
      </fieldset></GlassCard
    >
    <GlassCard
      class="span-12 tw:[grid-column:span_12]"
      title="История запросов"
      icon="clock"
      subtitle="Последние завершённые запросы · передаются провайдером"
      ><template #action><div class="history-actions tw:flex tw:gap-[7px]"><button class="button secondary tw:min-h-[34px] tw:py-[6px] tw:px-[10px] tw:inline-flex tw:items-center tw:justify-center tw:gap-[6px] tw:rounded-[9px] tw:whitespace-nowrap" :disabled="!visibleRows.length" @click="copyHistory"><DashIcon name="copy" :size="16" />Копировать</button><button class="button secondary tw:min-h-[34px] tw:py-[6px] tw:px-[10px] tw:inline-flex tw:items-center tw:justify-center tw:gap-[6px] tw:rounded-[9px] tw:whitespace-nowrap" :disabled="!visibleRows.length" @click="clearHistory"><DashIcon name="trash" :size="16" />Очистить</button></div></template><div v-if="visibleRows.length" class="table-scroll tw:overflow-x-auto">
        <table>
          <thead>
            <tr>
              <th>Обнаружено</th>
              <th>Prompt</th>
              <th>Cached</th>
              <th>Output</th>
              <th>Prefill t/s</th>
              <th>Decode t/s</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="r in visibleRows" :key="r.id">
              <td>
                {{ new Date(r.timestamp_ms).toLocaleTimeString(d.settings.value.language) }}
              </td>
              <td>{{ fmt(r.prompt_tokens) }}</td>
              <td>{{ fmt(r.cached_tokens) }}</td>
              <td>{{ fmt(r.completion_tokens) }}</td>
              <td>{{ fmt(r.prefill_tps, 1) }}</td>
              <td>{{ fmt(r.decode_tps, 1) }}</td>
            </tr>
          </tbody>
        </table>
      </div>
      <div v-else class="empty tw:py-[24px] tw:px-[10px] tw:text-center tw:text-[color:var(--muted)] tw:rounded-[12px] tw:text-[13px]">{{ rows.length ? "История очищена · новые запросы появятся здесь" : "Провайдер пока не передал завершённые запросы" }}</div></GlassCard
    >
  </div>
</template>

<style scoped>
/* Keep the LLM history legend comfortably above the card's bottom edge. */
.llm-hero{padding-bottom:30px}
.llm-hero :deep(.signature-chart){margin-bottom:8px}
</style>
