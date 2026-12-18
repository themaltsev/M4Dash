<script setup lang="ts">
import { appearance, presets, validHex, type LanguageCode } from "~/utils/model";
const d = useDash(),
  c = d.settings;
const sounds = useUiSounds();
const hex = ref(c.value.accent);
watch(
  () => c.value.accent,
  (v) => {
    hex.value = v;
  },
);
function setHex() {
  if (validHex(hex.value)) c.value.accent = hex.value.toUpperCase();
}
const languageOptions: { value: LanguageCode; label: string }[] = [
  { value: "ru", label: "🇷🇺 Русский" },
  { value: "en", label: "🇬🇧 English" },
  { value: "pt-BR", label: "🇧🇷 Português (Brasil)" },
  { value: "fa", label: "🇮🇷 فارسی" },
  { value: "es", label: "🇪🇸 Español" },
  { value: "fr", label: "🇫🇷 Français" },
  { value: "it", label: "🇮🇹 Italiano" },
  { value: "zh-CN", label: "🇨🇳 中文" },
];
const refreshOptions = computed(() => [...new Set([200,500,1000,2000,5000,c.value.refresh_ms])].sort((a,b)=>a-b).map(value=>({value,label:value+" мс"})));
const updateBusy = computed(() => ["checking", "downloading", "installing"].includes(d.updateState.value.state));
const updateProgressPct = computed(() => d.updateState.value.state === "downloading"
  ? d.updateState.value.progress_pct ?? null
  : null);
const updateProgressIndeterminate = computed(() => updateBusy.value && updateProgressPct.value === null);
const updateProgressLabel = computed(() => {
  const state = d.updateState.value;
  if (state.state === "checking") return "Проверяем наличие обновления…";
  if (state.state === "installing") return "Запускаем установщик…";
  if (state.state === "downloading") return updateProgressPct.value === null
    ? `Скачиваем версию ${state.version}…`
    : `Скачивание установщика · ${updateProgressPct.value}%`;
  return "";
});
const updateLabel = computed(() => ({
  idle: "Проверить обновления", checking: "Проверяем…", available: "Найдено обновление",
  downloading: "Скачиваем обновление…", downloaded: "Перезапустить и обновить",
  installing: "Перезапуск…", up_to_date: "Проверить ещё раз", error: "Повторить проверку",
}[d.updateState.value.state]));
const updateDescription = computed(() => {
  const state = d.updateState.value;
  if (state.state === "downloaded") return `Версия ${state.version} загружена. Приложение закроется и запустится снова после нажатия кнопки.`;
  if (state.state === "downloading") return `Загружается версия ${state.version} в фоне. Приложением можно продолжать пользоваться.`;
  if (state.state === "up_to_date") return "Установлена последняя версия.";
  if (state.state === "error") return "Не удалось проверить или скачать обновление. Можно попробовать ещё раз.";
  return "Проверка и загрузка выполняются в фоне; установка начнётся только после перезапуска.";
});
</script>
<template>
  <div class="page-heading tw:flex tw:items-end tw:justify-between tw:gap-[20px] tw:mb-[24px]">
    <div>
      <div class="eyebrow tw:text-[10px] tw:tracking-[2px] tw:text-[color:var(--muted)] tw:font-bold tw:flex tw:items-center tw:gap-[8px] tw:mb-[8px]"><span /> MAKE IT YOURS</div>
      <h1>Общие <span class="accent-text">настройки</span></h1>
      <p>Управление приложением, оформлением и системной интеграцией.</p>
    </div>
    <span class="pill"
      ><DashIcon name="settings" :size="16" />
      {{ d.status.value?.version ?? "—" }}</span
    >
  </div>
  <div class="bento tw:grid tw:grid-cols-12 tw:gap-[16px] tw:items-stretch">
    <GlassCard
      class="span-6 tw:[grid-column:span_6]"
      title="Основные настройки"
      icon="settings"
      subtitle="Поведение фонового агента"
      ><fieldset :disabled="!d.canEdit.value">
        <SettingRow
          label="Язык интерфейса"
          description="Меняет язык всего интерфейса M4Dash"
          ><M4Select v-model="c.language" :options="languageOptions" label="Язык интерфейса" /></SettingRow
        ><SettingRow
          label="Интервал обновления"
          description="Частота опроса датчиков агентом"
          ><M4Select v-model="c.refresh_ms" :options="refreshOptions" label="Интервал обновления" /></SettingRow
        ><SettingRow
          label="Системная панель"
          description="Показывать мониторинг в панели задач"
          ><GlassToggle
            v-model="c.show_taskbar"
            label="Системная панель"
            :disabled="!d.status.value?.capabilities.taskbar" /></SettingRow
        ><SettingRow
          label="Автозапуск"
          description="Запускать агент вместе с ОС"
          ><GlassToggle
            v-model="c.autostart"
            label="Автозапуск"
            :disabled="!d.status.value?.capabilities.autostart"
        /></SettingRow>
      </fieldset>
      <div class="inline-note tw:flex tw:items-start tw:gap-[8px] tw:p-[12px] tw:rounded-[12px] tw:text-[color:var(--secondary)] tw:text-[12px] tw:mt-[15px]">
        <DashIcon name="info" /><span>{{ d.demo.value ? "Демо: изменения сохраняются только в памяти страницы." : "Настройки хранятся в Rust-агенте, закрытие вкладки не останавливает мониторинг." }}</span>
      </div></GlassCard
    >
    <GlassCard
      class="span-6 tw:[grid-column:span_6]"
      title="Оформление"
      icon="palette"
      subtitle="M4 Obsidian Glass · изменения видны сразу"
      ><template #action
        ><button
          class="button secondary tw:min-h-[39px] tw:py-[9px] tw:px-[15px] tw:inline-flex tw:items-center tw:justify-center tw:gap-[8px] tw:rounded-[10px] tw:whitespace-nowrap"
          :disabled="!d.canEdit.value"
          @click="Object.assign(c, appearance)"
        >
          Сбросить
        </button></template
      >
      <fieldset :disabled="!d.canEdit.value">
        <SettingRow label="Тема интерфейса"
          ><div class="segments tw:flex tw:items-center tw:p-[3px] tw:rounded-[11px] tw:gap-[3px] tw:flex-wrap">
            <button
              v-for="t in [
                { id: 'system', label: 'Система' },
                { id: 'dark', label: 'Тёмная' },
                { id: 'light', label: 'Светлая' },
              ] as const"
              :key="t.id"
              :aria-pressed="c.theme === t.id"
              :class="{ selected: c.theme === t.id }"
              data-sound="theme"
              @click="c.theme = t.id"
            >
              {{ t.label }}
            </button>
          </div></SettingRow
        ><SettingRow
          label="Акцентный цвет"
          description="Единый цвет кнопок, графиков и навигации"
          ><div class="swatches tw:flex tw:gap-[9px] tw:flex-wrap tw:justify-end">
            <button
              v-for="p in presets"
              :key="p.hex"
              :title="p.name"
              :aria-label="p.name"
              :aria-pressed="c.accent.toUpperCase() === p.hex"
              :class="{ chosen: c.accent.toUpperCase() === p.hex }"
              :style="{ background: p.hex }"
              data-sound="accent"
              @click="c.accent = p.hex"
            /></div></SettingRow
        ><SettingRow label="Свой цвет"
          ><div class="color-control tw:flex tw:items-center tw:gap-[9px]">
            <input v-model="c.accent" type="color" aria-label="Акцент" /><input
              v-model="hex"
              class="hex"
              maxlength="7"
              aria-label="HEX акцента"
              :aria-invalid="!validHex(hex)"
              @input="setHex"
              @blur="hex = c.accent"
              @keydown.enter="setHex"
            /></div></SettingRow
        ><SettingRow label="Прозрачность карточек"
          ><div class="range-control tw:flex tw:items-center tw:gap-[12px] tw:w-[235px] tw:max-w-full">
            <input
              v-model.number="c.opacity"
              type="range"
              min="0.55"
              max="1"
              step="0.01"
              aria-label="Прозрачность карточек"
            /><output>{{ Math.round(c.opacity * 100) }}%</output>
          </div></SettingRow
        ><SettingRow
          label="Размытие фона"
          description="CSS blur содержимого страницы, не рабочего стола"
          ><div class="range-control tw:flex tw:items-center tw:gap-[12px] tw:w-[235px] tw:max-w-full">
            <input
              v-model.number="c.blur"
              type="range"
              min="0"
              max="32"
              step="1"
              aria-label="Размытие"
            /><output>{{ c.blur }} px</output>
          </div></SettingRow
        ><SettingRow label="Интенсивность свечения"
          ><div class="range-control tw:flex tw:items-center tw:gap-[12px] tw:w-[235px] tw:max-w-full">
            <input
              v-model.number="c.glow"
              type="range"
              min="0"
              max="1"
              step="0.05"
              aria-label="Свечение"
            /><output>{{ Math.round(c.glow * 100) }}%</output>
          </div></SettingRow
        >
      </fieldset></GlassCard
    >
    <GlassCard class="span-6 tw:[grid-column:span_6]" title="Звуки интерфейса" icon="volume" subtitle="Фирменные эффекты M4 · настройки браузера">
      <SettingRow label="Звуковые эффекты" description="Нажатия, переключатели, настройки и уведомления">
        <GlassToggle data-sound="none" :model-value="sounds.enabled.value" label="Звуковые эффекты" @update:model-value="sounds.setEnabled" />
      </SettingRow>
      <SettingRow label="Громкость">
        <div class="range-control tw:flex tw:items-center tw:gap-[12px] tw:w-[235px] tw:max-w-full"><input type="range" min="0" max="1" step="0.05" :value="sounds.volume.value" aria-label="Громкость звуков" :disabled="!sounds.enabled.value" @input="sounds.setVolume(Number(($event.target as HTMLInputElement).value))" /><output>{{ Math.round(sounds.volume.value * 100) }}%</output></div>
      </SettingRow>
    </GlassCard>
    <GlassCard class="span-6 tw:[grid-column:span_6] updates-card" title="Обновления" icon="refresh">
      <div v-if="updateBusy" class="update-progress-state">
        <div
          class="update-progress"
          role="progressbar"
          aria-valuemin="0"
          aria-valuemax="100"
          :aria-valuenow="updateProgressPct ?? undefined"
          :aria-label="updateProgressLabel"
        ><div :class="{ indeterminate: updateProgressIndeterminate }" :style="updateProgressPct === null ? {} : { width: `${updateProgressPct}%` }" /></div>
      </div>
      <div class="update-row tw:flex tw:items-center tw:gap-[12px]">
        <div>
          <small class="muted">Текущая версия</small>
          <h2>{{ d.status.value?.version ?? "—" }}</h2>
          <p class="muted">
            {{ d.status.value?.platform ?? "—" }} ·
            {{ d.status.value?.architecture ?? "—" }}
          </p>
          <p class="muted">{{ updateDescription }}</p>
        </div>
        <button
          class="button secondary tw:min-h-[39px] tw:py-[9px] tw:px-[15px] tw:inline-flex tw:items-center tw:justify-center tw:gap-[8px] tw:rounded-[10px] tw:whitespace-nowrap"
          :disabled="
            !d.canEdit.value ||
            d.demo.value ||
            !d.status.value?.capabilities.updates ||
            updateBusy
          "
          @click="d.updateState.value.state === 'downloaded' ? d.restartAndUpdate() : d.checkUpdates()"
        >
          <DashIcon name="refresh" /> {{ updateLabel }}
        </button>
      </div>
      <SettingRow
        label="Проверять обновления при запуске"
        description="Автоматически искать новую версию при старте M4Dash"
        ><GlassToggle
          v-model="c.check_updates_on_start"
          label="Проверять обновления при запуске"
          :disabled="!d.canEdit.value || !d.status.value?.capabilities.updates"
        /></SettingRow>
    </GlassCard
    >
  </div>
</template>

<style scoped>
/* Overlay the progress bar in the header: it appears only while busy and never enters layout flow. */
.update-progress-state{position:absolute;top:38px;right:20px;width:clamp(120px,30%,180px);height:8px;z-index:1}
@media(max-width:520px){.update-progress-state{top:38px;right:16px;width:clamp(88px,28%,140px)}}
.update-row{flex-wrap:wrap}
.update-row>div{flex:1 1 180px;min-width:0;overflow-wrap:anywhere}
.update-row>.button{flex:0 0 164px;width:164px;height:42px;min-width:164px;max-width:164px;padding:6px 10px;white-space:normal;text-align:center;line-height:1.2}
.update-row>.button svg{flex:none}
.update-progress{height:8px;overflow:hidden;border:1px solid var(--border);border-radius:999px;background:var(--control)}
.update-progress>div{height:100%;border-radius:inherit;background:linear-gradient(90deg,var(--accent),var(--accent-bright));box-shadow:0 0 10px var(--accent-soft);transition:width .2s ease}
.update-progress>div.indeterminate{width:35%;animation:update-progress-move 1.15s ease-in-out infinite alternate}
@keyframes update-progress-move{from{transform:translateX(0)}to{transform:translateX(185%)}}
@media(prefers-reduced-motion:reduce){.update-progress>div{transition:none}.update-progress>div.indeterminate{animation:none;width:65%}}
</style>
