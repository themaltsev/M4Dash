<script setup lang="ts">
import { fmt, quantity, gib, finite, phaseLabel } from "~/utils/model";
const d = useDash(),
  c = d.settings,
  l = computed(() => d.snapshot.value.llm);
const contextPct = computed(() =>
  finite(l.value?.context_used) &&
  finite(l.value?.context_total) &&
  l.value.context_total > 0
    ? (l.value.context_used / l.value.context_total) * 100
    : null,
);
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
    : null,
);
const rows = computed(() =>
  [...(l.value?.requests ?? [])]
    .sort((a, b) => b.timestamp_ms - a.timestamp_ms)
    .slice(0, 30),
);
</script>
<template>
  <div class="page-heading">
    <div>
      <div class="eyebrow"><span /> LOCAL INTELLIGENCE</div>
      <h1>Мониторинг <span class="accent-text">LLM</span></h1>
      <p>
        Фазы inference, скорость токенизации и генерации, использование
        контекста.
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
  <div class="bento">
    <GlassCard
      class="span-12 llm-hero"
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
      <h2 class="model-name">{{ l?.model ?? "Модель не обнаружена" }}</h2>
      <div class="llm-stats">
        <div>
          <small>Текущая скорость · {{ phaseLabel(l?.phase) }}</small
          ><strong class="live-number">{{ quantity(live, "t/s", 1) }}</strong>
        </div>
        <div>
          <small>Последний Prefill</small
          ><strong>{{ quantity(l?.prefill_last_tps, "t/s", 1) }}</strong
          ><small>Последний запрос</small>
        </div>
        <div>
          <small>Последний Decode</small
          ><strong>{{ quantity(l?.decode_last_tps, "t/s", 1) }}</strong
          ><small>Последний запрос</small>
        </div>
        <div>
          <small>Cache Hit</small
          ><strong>{{ quantity(l?.cache_hit_pct, "%", 1) }}</strong>
        </div>
      </div>
      <ProgressBar
        v-if="l?.phase === 'prefill' && finite(l.progress_pct)"
        :value="l.progress_pct"
        label="Прогресс prefill" /><Sparkline
        :values="d.history.value.llm ?? []"
        :max="Math.max(1, ...(d.history.value.llm ?? []))"
        label="История активной скорости LLM, t/s"
    /></GlassCard>
    <GlassCard class="span-6" title="Контекстное окно" icon="layout"
      ><div class="metric-body">
        <div class="big-number">{{ quantity(contextPct, "%", 1) }}</div>
        <div class="metric-details">
          {{ fmt(l?.context_used) }} / {{ fmt(l?.context_total) }} токенов
        </div>
      </div>
      <ProgressBar :value="contextPct" />
      <div class="three-stats">
        <div>
          <small>Prompt</small><strong>{{ fmt(l?.prompt_tokens) }}</strong>
        </div>
        <div>
          <small>Cached</small><strong>{{ fmt(l?.cached_tokens) }}</strong>
        </div>
        <div>
          <small>Completion</small
          ><strong>{{ fmt(l?.completion_tokens) }}</strong>
        </div>
      </div></GlassCard
    >
    <GlassCard class="span-6" title="Видеопамять" icon="gpu"
      ><div class="metric-body">
        <div class="big-number">{{ quantity(vramPct, "%", 1) }}</div>
        <div class="metric-details">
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
      class="span-12"
      title="Провайдер LLM"
      icon="settings"
      subtitle="Автоматический режим: RustingStrata → LM Studio"
      ><fieldset :disabled="!d.canEdit.value">
        <SettingRow label="Режим провайдера"
          ><select v-model="c.llm_provider">
            <option value="automatic">Автоопределение</option>
            <option value="rustingstrata">RustingStrata</option>
            <option value="lmstudio">LM Studio</option>
          </select></SettingRow
        >
        <div class="provider-grid">
          <div v-if="c.llm_provider !== 'rustingstrata'" class="subcard">
            <h3>LM Studio</h3>
            <label
              >Адрес API<input
                v-model="c.llm_api"
                type="url"
                placeholder="http://127.0.0.1:1234" /></label
            ><label
              >Путь к LMS (необязательно)<input
                v-model="c.lms_path"
                placeholder="Автоматическое определение"
            /></label>
          </div>
          <div v-if="c.llm_provider !== 'lmstudio'" class="subcard">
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
      class="span-12"
      title="История запросов"
      icon="clock"
      subtitle="Завершённые запросы · не live"
      ><div v-if="rows.length" class="table-scroll">
        <table>
          <thead>
            <tr>
              <th>Время</th>
              <th>Prompt</th>
              <th>Cached</th>
              <th>Output</th>
              <th>Prefill t/s</th>
              <th>Decode t/s</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="r in rows" :key="r.id">
              <td>
                {{ new Date(r.timestamp_ms).toLocaleTimeString("ru-RU") }}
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
      <div v-else class="empty">Нет завершённых запросов</div></GlassCard
    >
  </div>
</template>
