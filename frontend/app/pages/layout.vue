<script setup lang="ts">
import { move, taskbarMetricOptions } from "~/utils/model";
const d = useDash(),
  c = d.settings;
const cPush = useCPush();
const fontBusy = ref(false);
const fonts = ["Segoe UI", "Arial", "Inter", "system-ui", "Consolas", "SF Pro Text", "Ubuntu", "Roboto"];
const fontOptions = computed(() => [...new Set([...fonts, ...Object.keys(c.value.custom_fonts ?? {}), c.value.font_family])].map(value => ({ value, label: value })));
const options = computed(() => taskbarMetricOptions(c.value, d.status.value, d.snapshot.value));
async function addFont(event: Event) {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  input.value = "";
  if (!file) return;
  fontBusy.value = true;
  try {
    const family = await d.uploadFont(file);
    c.value.font_family = family;
    cPush.show({ title: "Шрифт добавлен", text: `${family} сохранён рядом с M4Dash и будет применён автоматически.`, tone: "success" });
  } catch (error) {
    cPush.show({ title: "Не удалось добавить шрифт", text: error instanceof Error ? error.message : String(error), tone: "error" });
  } finally {
    fontBusy.value = false;
  }
}
function choices(value: string) {
  const all = options.value.map(m => ({ value: m.id, label: m.label }));
  return value && !all.some(m => m.value === value)
    ? [{ value, label: value + " (недоступен)" }, ...all] : all;
}
function add() {
  c.value.groups.push({
    id: crypto.randomUUID(),
    name: `Группа ${c.value.groups.length + 1}`,
    top: "",
    bottom: "",
    width: 150,
  });
}
function reorder(from: number, to: number) {
  if (d.canEdit.value) c.value.groups = move(c.value.groups, from, to);
}
</script>
<template>
  <div class="page-heading tw:flex tw:items-end tw:justify-between tw:gap-[20px] tw:mb-[24px]">
    <div>
      <div class="eyebrow tw:text-[10px] tw:tracking-[2px] tw:text-[color:var(--muted)] tw:font-bold tw:flex tw:items-center tw:gap-[8px] tw:mb-[8px]"><span /> PERSONAL WORKSPACE</div>
      <h1>Расположение <span class="accent-text">показателей</span></h1>
      <p>Настройте группы, последовательность и вид системной панели.</p>
    </div>
    <button
      class="button primary tw:min-h-[39px] tw:py-[9px] tw:px-[15px] tw:inline-flex tw:items-center tw:justify-center tw:gap-[8px] tw:rounded-[10px] tw:whitespace-nowrap"
      :disabled="!d.canEdit.value || !d.status.value?.capabilities.taskbar"
      @click="add"
    >
      <DashIcon name="plus" />Добавить группу
    </button>
  </div>
  <div v-if="!d.status.value?.capabilities.taskbar" class="banner warning tw:flex tw:gap-[10px] tw:items-center tw:py-[12px] tw:px-[16px] tw:mb-[16px] tw:rounded-[12px] tw:text-[13px] tw:[overflow-wrap:anywhere]">
    Интеграция системной панели на этой платформе пока недоступна.
  </div>
  <div class="bento tw:grid tw:grid-cols-12 tw:gap-[16px] tw:items-stretch">
  <GlassCard
    class="span-6 tw:[grid-column:span_6]"
    title="Системная панель"
    icon="monitor"
    subtitle="Шрифт и цвет нативного виджета"
  ><fieldset :disabled="!d.canEdit.value || !d.status.value?.capabilities.taskbar">
    <SettingRow label="Шрифт">
      <div class="font-control tw:flex tw:items-center tw:gap-[8px] tw:flex-wrap tw:justify-end">
        <M4Select v-model="c.font_family" :options="fontOptions" label="Шрифт системной панели" />
        <div class="font-upload-control" :class="{ 'font-upload-disabled': !d.canEdit.value || !d.status.value?.capabilities.taskbar || d.demo.value || fontBusy }">
          <span class="button secondary font-upload-label tw:min-h-[39px] tw:py-[8px] tw:px-[12px] tw:inline-flex tw:items-center tw:justify-center tw:gap-[6px] tw:rounded-[10px] tw:whitespace-nowrap" aria-hidden="true">
            <DashIcon name="plus" />{{ fontBusy ? "Добавляем" : "Добавить шрифт" }}
          </span>
          <input class="font-file-input" type="file" accept=".ttf,.otf,font/ttf,font/otf" aria-label="Добавить шрифт TTF или OTF" :disabled="!d.canEdit.value || !d.status.value?.capabilities.taskbar || d.demo.value || fontBusy" @change="addFont" />
        </div>
      </div>
    </SettingRow>
    <SettingRow label="Размер текста">
      <div class="range-control tw:flex tw:items-center tw:gap-[12px] tw:w-[235px] tw:max-w-full">
        <input v-model.number="c.font_size" type="range" min="8" max="24" step="0.5" aria-label="Размер текста" />
        <output>{{ c.font_size }} px</output>
      </div>
    </SettingRow>
    <SettingRow label="Цвет текста">
      <div class="color-control tw:flex tw:items-center tw:gap-[9px]">
        <input v-model="c.text_color" type="color" aria-label="Цвет текста" />
        <code>{{ c.text_color }}</code>
      </div>
    </SettingRow>
  </fieldset>
  </GlassCard>
  <GlassCard
    class="span-6 tw:[grid-column:span_6]"
    title="Панель задач"
    icon="monitor"
    subtitle="Изменения применяются и сохраняются автоматически"
    ><TaskbarPreview compact /><SettingRow
      label="Отступ между колонками"
      description="Расстояние между группами в пикселях"
      ><div class="range-control tw:flex tw:items-center tw:gap-[12px] tw:w-[235px] tw:max-w-full">
        <input
          v-model.number="c.column_spacing"
          class="spacing-slider"
          :style="{ '--spacing-fill': Math.max(0, Math.min(100, c.column_spacing)) + '%' }"
          type="range"
          min="0"
          max="100"
          step="1"
          :disabled="!d.canEdit.value || !d.status.value?.capabilities.taskbar"
          aria-label="Отступ между колонками"
        /><output>{{ c.column_spacing }} px</output>
      </div></SettingRow
    ><SettingRow
      label="Отступ от стрелки трея"
      description="Расстояние от стрелки скрытых значков в системном трее"
      ><div class="range-control tw:flex tw:items-center tw:gap-[12px] tw:w-[235px] tw:max-w-full">
        <input
          v-model.number="c.taskbar_right_margin"
          class="spacing-slider"
          :style="{ '--spacing-fill': Math.max(0, Math.min(400, c.taskbar_right_margin)) / 4 + '%' }"
          type="range"
          min="0"
          max="400"
          step="1"
          :disabled="!d.canEdit.value || !d.status.value?.capabilities.taskbar"
          aria-label="Отступ от стрелки системного трея"
        /><output>{{ c.taskbar_right_margin }} px</output>
      </div></SettingRow
    ></GlassCard
  >
  </div>
  <GlassCard
    class="section-gap tw:mt-[16px]"
    title="Пользовательские группы"
    icon="layout"
    subtitle="Перетаскивайте группы или меняйте порядок стрелками. Каждая группа содержит две строки."
    ><template #action
      ><span class="pill">{{ c.groups.length }} групп</span></template
    >
    <div v-if="!c.groups.length" class="empty tw:py-[24px] tw:px-[10px] tw:text-center tw:text-[color:var(--muted)] tw:rounded-[12px] tw:text-[13px]">
      Нет групп. Добавьте первую группу.
    </div>
    <fieldset
      :disabled="!d.canEdit.value || !d.status.value?.capabilities.taskbar"
      class="groups tw:grid tw:gap-[10px]"
    >
      <div
        v-for="(g, i) in c.groups"
        :key="g.id"
        class="group-row tw:grid tw:grid-cols-[minmax(130px,1fr)_minmax(0,3.5fr)_auto] tw:gap-[14px] tw:items-center tw:rounded-[13px] tw:p-[12px]"
      >
        <div class="group-name tw:flex tw:items-center tw:gap-[8px] tw:min-w-0">
          <span class="group-index tw:text-[11px] tw:text-[color:var(--accent-bright)]">{{
            String(i + 1).padStart(2, "0")
          }}</span
          ><label class="group-title-field">
            <small>Название группы</small>
            <input v-model="g.name" maxlength="64" :aria-label="`Название группы ${i + 1}`" />
          </label>
        </div>
        <div class="group-fields tw:grid tw:grid-cols-[1fr_1fr_minmax(140px,1fr)] tw:gap-[10px] tw:min-w-0">
          <label
            ><small>Верхняя строка</small
            ><M4Select v-model="g.top" :options="choices(g.top)" label="Верхний показатель" /></label
          ><label
            ><small>Нижняя строка</small
            ><M4Select v-model="g.bottom" :options="choices(g.bottom)" label="Нижний показатель" /></label
          ><label class="group-width-control"
            ><small>Ширина, px</small
            ><GroupWidthSlider
              v-model="g.width"
              :disabled="!d.canEdit.value || !d.status.value?.capabilities.taskbar"
              :label="`Ширина группы ${i + 1}`"
            /></label
          >
        </div>
        <div class="group-actions tw:flex tw:gap-[5px]">
          <button
            class="icon-button tw:grid tw:place-items-center tw:rounded-[9px] tw:w-[33px] tw:h-[33px] tw:flex-none"
            :disabled="i === 0"
            aria-label="Переместить вверх"
            @click="reorder(i, i - 1)"
          >
            <DashIcon name="up" /></button
          ><button
            class="icon-button tw:grid tw:place-items-center tw:rounded-[9px] tw:w-[33px] tw:h-[33px] tw:flex-none"
            :disabled="i === c.groups.length - 1"
            aria-label="Переместить вниз"
            @click="reorder(i, i + 1)"
          >
            <DashIcon name="down" /></button
          ><button
            class="icon-button danger tw:grid tw:place-items-center tw:rounded-[9px] tw:w-[33px] tw:h-[33px] tw:flex-none"
            aria-label="Удалить группу"
            @click="c.groups.splice(i, 1)"
          >
            <DashIcon name="trash" />
          </button>
        </div>
      </div>
    </fieldset>
    <button
      class="button secondary section-gap tw:mt-[16px] tw:min-h-[39px] tw:py-[9px] tw:px-[15px] tw:inline-flex tw:items-center tw:justify-center tw:gap-[8px] tw:rounded-[10px] tw:whitespace-nowrap"
      :disabled="!d.canEdit.value || !d.status.value?.capabilities.taskbar"
      @click="add"
    >
      <DashIcon name="plus" /> Добавить группу
    </button></GlassCard
  >
</template>

<style scoped>
.font-upload-control{position:relative;display:inline-flex;cursor:pointer}
.font-upload-label{pointer-events:none}
.font-upload-control:hover .font-upload-label{border-color:var(--accent)}
.font-upload-control:focus-within .font-upload-label{outline:2px solid var(--accent);outline-offset:2px}
.font-upload-label:focus-within{outline:2px solid var(--accent);outline-offset:2px}
.font-file-input{position:absolute!important;inset:0!important;width:100%!important;height:100%!important;min-height:0!important;max-width:none!important;margin:0!important;padding:0!important;opacity:0!important;cursor:pointer!important;z-index:2;display:block!important}
.font-file-input:disabled{cursor:not-allowed}
.font-upload-disabled{opacity:.5;cursor:not-allowed}
.group-title-field{display:grid;gap:4px;flex:1;min-width:0}
.group-title-field small{color:var(--muted);font-size:10px;line-height:1.2}
.spacing-slider{appearance:none;-webkit-appearance:none;min-height:32px;height:32px;background:transparent;--spacing-track:color-mix(in srgb,var(--secondary) 25%,var(--control));--spacing-fill:0%}
.spacing-slider::-webkit-slider-runnable-track{height:6px;border-radius:99px;background:linear-gradient(to right,var(--accent) 0 var(--spacing-fill),var(--spacing-track) var(--spacing-fill) 100%)}
.spacing-slider::-webkit-slider-thumb{appearance:none;-webkit-appearance:none;width:18px;height:18px;margin-top:-6px;border:1px solid var(--accent-border);border-radius:50%;background:var(--accent);box-shadow:0 1px 4px var(--shadow)}
.spacing-slider::-moz-range-track{height:6px;background:var(--spacing-track);border-radius:99px}
.spacing-slider::-moz-range-progress{height:6px;background:var(--accent);border-radius:99px}
.spacing-slider::-moz-range-thumb{width:18px;height:18px;border:1px solid var(--accent-border);border-radius:50%;background:var(--accent);box-shadow:0 1px 4px var(--shadow)}
@media(forced-colors:active){.spacing-slider{appearance:auto;-webkit-appearance:auto}}
</style>
