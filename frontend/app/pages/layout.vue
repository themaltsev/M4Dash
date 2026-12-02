<script setup lang="ts">
import { move } from "~/utils/model";
const d = useDash(),
  c = d.settings;
const drag = ref(-1);
const sounds = useUiSounds();
const options = computed(() => [
  { id: "", label: "Не выбрано" },
  ...(d.status.value?.metric_options ?? []).filter(
    (m) => m.id !== "" && c.value.enabled[m.id] !== false,
  ),
]);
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
function drop(i: number) {
  if (drag.value >= 0 && drag.value !== i && d.canEdit.value) { reorder(drag.value, i); sounds.play("toggle"); }
  drag.value = -1;
}
</script>
<template>
  <div class="page-heading">
    <div>
      <div class="eyebrow"><span /> PERSONAL WORKSPACE</div>
      <h1>Расположение <span class="accent-text">показателей</span></h1>
      <p>Настройте группы, последовательность и вид системной панели.</p>
    </div>
    <button
      class="button primary"
      :disabled="!d.canEdit.value || !d.status.value?.capabilities.taskbar"
      @click="add"
    >
      <DashIcon name="plus" />Добавить группу
    </button>
  </div>
  <div v-if="!d.status.value?.capabilities.taskbar" class="banner warning">
    Интеграция системной панели на этой платформе пока недоступна.
  </div>
  <GlassCard
    title="Панель задач"
    icon="monitor"
    subtitle="Предпросмотр изменений перед сохранением"
    ><TaskbarPreview /><SettingRow
      label="Отступ между колонками"
      description="Расстояние между группами в пикселях"
      ><div class="range-control">
        <input
          v-model.number="c.column_spacing"
          class="spacing-slider"
          :style="{ '--spacing-fill': Math.max(0, Math.min(100, c.column_spacing)) + '%' }"
          type="range"
          min="0"
          max="100"
          :disabled="!d.canEdit.value || !d.status.value?.capabilities.taskbar"
          aria-label="Отступ между колонками"
        /><output>{{ c.column_spacing }} px</output>
      </div></SettingRow
    ></GlassCard
  >
  <GlassCard
    class="section-gap"
    title="Пользовательские группы"
    icon="layout"
    subtitle="Перетаскивайте группы или меняйте порядок стрелками. Каждая группа содержит две строки."
    ><template #action
      ><span class="pill">{{ c.groups.length }} групп</span></template
    >
    <div v-if="!c.groups.length" class="empty">
      Нет групп. Добавьте первую группу.
    </div>
    <fieldset
      :disabled="!d.canEdit.value || !d.status.value?.capabilities.taskbar"
      class="groups"
    >
      <div
        v-for="(g, i) in c.groups"
        :key="g.id"
        class="group-row"
        :class="{ dragging: drag === i }"
        :draggable="d.canEdit.value && !!d.status.value?.capabilities.taskbar"
        @dragstart="
          drag = i;
          $event.dataTransfer?.setData('text/plain', g.id);
        "
        @dragend="drag = -1"
        @dragover.prevent
        @drop.prevent="drop(i)"
      >
        <div class="group-name">
          <DashIcon name="grip" /><span class="group-index">{{
            String(i + 1).padStart(2, "0")
          }}</span
          ><input
            v-model="g.name"
            maxlength="64"
            :aria-label="`Название группы ${i + 1}`"
          />
        </div>
        <div class="group-fields">
          <label
            ><small>Верхняя строка</small
            ><select v-model="g.top">
              <option
                v-if="g.top && !options.some((m) => m.id === g.top)"
                :value="g.top"
              >
                {{ g.top }} (недоступен)
              </option>
              <option v-for="m in options" :key="m.id" :value="m.id">
                {{ m.label }}
              </option>
            </select></label
          ><label
            ><small>Нижняя строка</small
            ><select v-model="g.bottom">
              <option
                v-if="g.bottom && !options.some((m) => m.id === g.bottom)"
                :value="g.bottom"
              >
                {{ g.bottom }} (недоступен)
              </option>
              <option v-for="m in options" :key="m.id" :value="m.id">
                {{ m.label }}
              </option>
            </select></label
          ><label
            ><small>Ширина, px</small
            ><input
              v-model.number="g.width"
              type="number"
              min="40"
              max="600"
              step="5"
          /></label>
        </div>
        <div class="group-actions">
          <button
            class="icon-button"
            :disabled="i === 0"
            aria-label="Переместить вверх"
            @click="reorder(i, i - 1)"
          >
            <DashIcon name="up" /></button
          ><button
            class="icon-button"
            :disabled="i === c.groups.length - 1"
            aria-label="Переместить вниз"
            @click="reorder(i, i + 1)"
          >
            <DashIcon name="down" /></button
          ><button
            class="icon-button danger"
            aria-label="Удалить группу"
            @click="c.groups.splice(i, 1)"
          >
            <DashIcon name="trash" />
          </button>
        </div>
      </div>
    </fieldset>
    <button
      class="button secondary section-gap"
      :disabled="!d.canEdit.value || !d.status.value?.capabilities.taskbar"
      @click="add"
    >
      <DashIcon name="plus" /> Добавить группу
    </button></GlassCard
  >
</template>

<style scoped>
.spacing-slider{appearance:none;-webkit-appearance:none;min-height:32px;height:32px;background:transparent;--spacing-track:color-mix(in srgb,var(--secondary) 25%,var(--control));--spacing-fill:0%}
.spacing-slider::-webkit-slider-runnable-track{height:6px;border-radius:99px;background:linear-gradient(to right,var(--accent) 0 var(--spacing-fill),var(--spacing-track) var(--spacing-fill) 100%)}
.spacing-slider::-webkit-slider-thumb{appearance:none;-webkit-appearance:none;width:18px;height:18px;margin-top:-6px;border:1px solid var(--accent-border);border-radius:50%;background:var(--accent);box-shadow:0 1px 4px var(--shadow)}
.spacing-slider::-moz-range-track{height:6px;background:var(--spacing-track);border-radius:99px}
.spacing-slider::-moz-range-progress{height:6px;background:var(--accent);border-radius:99px}
.spacing-slider::-moz-range-thumb{width:18px;height:18px;border:1px solid var(--accent-border);border-radius:50%;background:var(--accent);box-shadow:0 1px 4px var(--shadow)}
@media(forced-colors:active){.spacing-slider{appearance:auto;-webkit-appearance:auto}}
</style>
