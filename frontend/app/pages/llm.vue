<script setup lang="ts">
import { fmt, gib, finite, phaseLabel } from "~/utils/model";
const d = useDash(),
  c = d.settings,
  l = computed(() => d.snapshot.value.llm);
const providerOptions = [
  {value:"automatic",label:"Автоопределение"},
  {value:"rustingstrata",label:"RustingStrata"},
  {value:"lmstudio",label:"LM Studio"},
  {value:"llamacpp",label:"llama.cpp"},
  {value:"ollama",label:"Ollama"},
] as const;
// One endpoint editor; each provider keeps its own persisted address.
const selectedEndpoint = computed({
  get: () => ({rustingstrata:c.value.strata_api, llamacpp:c.value.llama_cpp_api, ollama:c.value.ollama_api, lmstudio:c.value.llm_api, automatic:c.value.llm_api}[c.value.llm_provider]),
  set: (url: string) => {
    switch (c.value.llm_provider) {
      case "rustingstrata": c.value.strata_api = url; break;
      case "llamacpp": c.value.llama_cpp_api = url; break;
      case "ollama": c.value.ollama_api = url; break;
      default: c.value.llm_api = url;
    }
  },
});
const endpointHint = computed(() => c.value.llm_provider === "automatic"
  ? "Автоопределение: RustingStrata → LM Studio. Здесь редактируется адрес LM Studio; адрес RustingStrata доступен при выборе этого провайдера."
  : c.value.llm_provider === "lmstudio"
    ? "LMS CLI определяется автоматически для расширенной локальной телеметрии."
    : c.value.llm_provider === "llamacpp"
      ? "Читаем /v1/models и /slots (запуск сервера с --slots)."
      : c.value.llm_provider === "ollama"
        ? "Читаем /api/ps. Скорость генерации этот endpoint не предоставляет."
        : "Подключение выполняет Rust-агент; браузер напрямую к inference API не обращается.");
const activeProvider = computed(() => l.value?.provider ?? ({rustingstrata:"RustingStrata",lmstudio:"LM Studio",llamacpp:"llama.cpp",ollama:"Ollama",automatic:"Автоопределение"}[c.value.llm_provider]));
const activeEndpoint = computed(() => {
  switch (l.value?.provider ?? c.value.llm_provider) {
    case "RustingStrata": case "rustingstrata": return c.value.strata_api;
    case "llama.cpp": case "llamacpp": return c.value.llama_cpp_api;
    case "Ollama": case "ollama": return c.value.ollama_api;
    default: return c.value.llm_api;
  }
});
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
      subtitle="Выберите движок и настройте его адрес API"
      ><fieldset :disabled="!d.canEdit.value">
        <div class="llm-provider-config">
          <div class="llm-provider-field">
            <label for="llm-provider-select">Провайдер</label>
            <M4Select id="llm-provider-select" v-model="c.llm_provider" :options="providerOptions" label="Провайдер LLM" />
          </div>
          <div class="llm-provider-field">
            <label for="llm-endpoint">Адрес API</label>
            <input id="llm-endpoint" v-model="selectedEndpoint" type="url"
              :placeholder="c.llm_provider === 'rustingstrata' ? 'http://127.0.0.1:18082' : c.llm_provider === 'llamacpp' ? 'http://127.0.0.1:8080' : c.llm_provider === 'ollama' ? 'http://127.0.0.1:11434' : 'http://127.0.0.1:1234'"
              autocomplete="url" spellcheck="false" />
          </div>
        </div>
        <p class="muted llm-provider-hint">{{ endpointHint }}</p>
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
.llm-hero .model-name{
  display:block;
  position:relative;
  margin:8px 0 22px;
  padding:0;
  line-height:1.25;
  overflow-wrap:anywhere;
}
.llm-hero .llm-stats{position:relative;clear:both}
.llm-hero :deep(.signature-chart){margin-bottom:8px}
</style>

<style scoped>
.llm-provider-config{display:grid;grid-template-columns:minmax(160px,220px) minmax(0,1fr);gap:14px;align-items:end}
.llm-provider-field{display:flex;flex-direction:column;gap:8px;min-width:0}
.llm-provider-field>label{font-size:12px;font-weight:600;color:var(--secondary)}
.llm-provider-field>input{width:100%;min-width:0;box-sizing:border-box}
.llm-provider-hint{margin-top:12px;line-height:1.5}
@media(max-width:560px){.llm-provider-config{grid-template-columns:minmax(0,1fr)}}
</style>
