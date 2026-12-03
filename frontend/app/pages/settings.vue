<script setup lang="ts">
import { appearance, presets, validHex } from "~/utils/model";
const d = useDash(),
  c = d.settings;
const sounds = useUiSounds();
const cPush = useCPush();
const fontInput = ref<HTMLInputElement | null>(null);
const fontBusy = ref(false);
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
const fonts = [
  "Segoe UI",
  "Arial",
  "Inter",
  "system-ui",
  "Consolas",
  "SF Pro Text",
  "Ubuntu",
  "Roboto",
];
const languageOptions = [{value:"ru",label:"Русский"},{value:"en",label:"English"}] as const;
const refreshOptions = computed(() => [...new Set([200,500,1000,2000,5000,c.value.refresh_ms])].sort((a,b)=>a-b).map(value=>({value,label:value+" мс"})));
const fontOptions = computed(() => [...new Set([...fonts,...Object.keys(c.value.custom_fonts ?? {}),c.value.font_family])].map(value=>({value,label:value})));
async function addFont(event: Event) {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  input.value = "";
  if (!file) return;
  fontBusy.value = true;
  try {
    const family = await d.uploadFont(file);
    c.value.font_family = family;
    cPush.show({ title: "Шрифт добавлен", text: `${family} сохранён рядом с M4Dash. Нажмите «Сохранить», чтобы применить выбор.`, tone: "success" });
  } catch (error) {
    cPush.show({ title: "Не удалось добавить шрифт", text: error instanceof Error ? error.message : String(error), tone: "error" });
  } finally {
    fontBusy.value = false;
  }
}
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
          label="Язык системной панели"
          description="Веб-интерфейс этой сборки на русском"
          ><M4Select v-model="c.language" :options="languageOptions" label="Язык системной панели" /></SettingRow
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
      title="Системная панель"
      icon="monitor"
      subtitle="Шрифт и цвет нативного виджета"
      ><fieldset
        :disabled="!d.canEdit.value || !d.status.value?.capabilities.taskbar"
      >
        <SettingRow label="Шрифт"
          ><div class="font-control tw:flex tw:items-center tw:gap-[8px] tw:flex-wrap tw:justify-end">
            <M4Select v-model="c.font_family" :options="fontOptions" label="Шрифт системной панели" />
            <button type="button" class="button secondary tw:min-h-[39px] tw:py-[8px] tw:px-[12px] tw:inline-flex tw:items-center tw:justify-center tw:gap-[6px] tw:rounded-[10px] tw:whitespace-nowrap" :disabled="!d.canEdit.value || !d.status.value?.capabilities.taskbar || d.demo.value || fontBusy" @click="fontInput?.click()">
              <DashIcon name="plus" />{{ fontBusy ? "Добавляем…" : "Добавить шрифт…" }}
            </button>
            <input ref="fontInput" class="font-file-input" type="file" accept=".ttf,.otf,font/ttf,font/otf" aria-label="Выбрать файл шрифта TTF или OTF" hidden @change="addFont" />
          </div></SettingRow
        ><SettingRow label="Размер текста"
          ><div class="range-control tw:flex tw:items-center tw:gap-[12px] tw:w-[235px] tw:max-w-full">
            <input
              v-model.number="c.font_size"
              type="range"
              min="8"
              max="24"
              step="0.5"
              aria-label="Размер текста"
            /><output>{{ c.font_size }} px</output>
          </div></SettingRow
        ><SettingRow label="Цвет текста"
          ><div class="color-control tw:flex tw:items-center tw:gap-[9px]">
            <input
              v-model="c.text_color"
              type="color"
              aria-label="Цвет текста"
            /><code>{{ c.text_color }}</code>
          </div></SettingRow
        >
      </fieldset>
      <TaskbarPreview
    /></GlassCard>
    <GlassCard
      class="span-8 tw:[grid-column:span_8]"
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
    <GlassCard
      class="span-4 tw:[grid-column:span_4]"
      title="Предпросмотр"
      icon="activity"
      subtitle="Образец оформления · не метрики"
      ><div class="appearance-preview">
        <div class="subcard tw:rounded-[14px] tw:p-[17px] tw:min-w-0">
          <div class="preview-label tw:flex tw:items-center tw:gap-[12px]">
            <span>Пример карточки</span
            ><span class="state live"><i />Active</span>
          </div>
          <strong class="big-number tw:text-[40px] tw:leading-[1.15] tw:tracking-[-1.4px] tw:font-bold tw:text-[color:var(--text)]">72%</strong
          ><ProgressBar :value="72" /><Sparkline
            :values="[24, 29, 18, 42, 35, 59, 45, 66, 54, 72]"
            label="Демонстрационный график"
          />
        </div>
        <div class="preview-controls tw:flex tw:items-center tw:gap-[12px]">
          <button class="button primary tw:min-h-[39px] tw:py-[9px] tw:px-[15px] tw:inline-flex tw:items-center tw:justify-center tw:gap-[8px] tw:rounded-[10px] tw:whitespace-nowrap" disabled>Primary</button
          ><button class="button secondary tw:min-h-[39px] tw:py-[9px] tw:px-[15px] tw:inline-flex tw:items-center tw:justify-center tw:gap-[8px] tw:rounded-[10px] tw:whitespace-nowrap" disabled>Secondary</button>
        </div>
        <div class="inline-note tw:flex tw:items-start tw:gap-[8px] tw:p-[12px] tw:rounded-[12px] tw:text-[color:var(--secondary)] tw:text-[12px] tw:mt-[15px]">
          <DashIcon name="check" /> Цвет статусов не зависит от акцента.
        </div>
      </div></GlassCard
    >
    <GlassCard class="span-6 tw:[grid-column:span_6]" title="Звуки интерфейса" icon="volume" subtitle="Фирменные эффекты M4 · настройки браузера">
      <SettingRow label="Звуковые эффекты" description="Нажатия, переключатели, настройки и уведомления">
        <GlassToggle data-sound="none" :model-value="sounds.enabled.value" label="Звуковые эффекты" @update:model-value="sounds.setEnabled" />
      </SettingRow>
      <SettingRow label="Громкость">
        <div class="range-control tw:flex tw:items-center tw:gap-[12px] tw:w-[235px] tw:max-w-full"><input type="range" min="0" max="1" step="0.05" :value="sounds.volume.value" aria-label="Громкость звуков" :disabled="!sounds.enabled.value" @input="sounds.setVolume(Number(($event.target as HTMLInputElement).value))" /><output>{{ Math.round(sounds.volume.value * 100) }}%</output></div>
      </SettingRow>
    </GlassCard>
    <GlassCard class="span-6 tw:[grid-column:span_6]" title="Обновления" icon="refresh"
      ><template #action v-if="updateBusy">
        <div class="update-progress-state">
          <div
            class="update-progress"
            role="progressbar"
            aria-valuemin="0"
            aria-valuemax="100"
            :aria-valuenow="updateProgressPct ?? undefined"
            :aria-label="updateProgressLabel"
          ><div :class="{ indeterminate: updateProgressIndeterminate }" :style="updateProgressPct === null ? {} : { width: `${updateProgressPct}%` }" /></div>
          <small>{{ updateProgressLabel }}</small>
        </div>
      </template>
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
    </GlassCard
    >
  </div>
</template>

<style scoped>
.update-progress-state{display:grid;gap:5px;width:min(320px,40vw);min-width:220px;margin:0}
.update-progress-state small{font-size:11px;color:var(--secondary)}
.update-progress{height:8px;overflow:hidden;border:1px solid var(--border);border-radius:999px;background:var(--control)}
.update-progress>div{height:100%;border-radius:inherit;background:linear-gradient(90deg,var(--accent),var(--accent-bright));box-shadow:0 0 10px var(--accent-soft);transition:width .2s ease}
.update-progress>div.indeterminate{width:35%;animation:update-progress-move 1.15s ease-in-out infinite alternate}
@keyframes update-progress-move{from{transform:translateX(0)}to{transform:translateX(185%)}}
@media(prefers-reduced-motion:reduce){.update-progress>div{transition:none}.update-progress>div.indeterminate{animation:none;width:65%}}
</style>
