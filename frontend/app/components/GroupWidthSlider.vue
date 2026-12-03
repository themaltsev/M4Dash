<script setup lang="ts">
const props = defineProps<{ modelValue: number; label: string; disabled?: boolean }>();
const emit = defineEmits<{ "update:modelValue": [value: number] }>();

const draft = ref(props.modelValue);
const fill = computed(() => `${((draft.value - 40) / 560) * 100}%`);

watch(() => props.modelValue, value => {
  if (value !== draft.value) draft.value = value;
});

function commit() {
  if (draft.value !== props.modelValue) emit("update:modelValue", draft.value);
}
</script>

<template>
  <div class="group-width-range">
    <input
      :value="draft"
      class="group-width-slider"
      type="range"
      min="40"
      max="600"
      step="8"
      :style="{ '--width-fill': fill }"
      :disabled="disabled"
      :aria-label="label"
      @input="draft = Number(($event.target as HTMLInputElement).value)"
      @change="commit"
    />
    <output>{{ draft }}</output>
  </div>
</template>

<style scoped>
.group-width-range{display:flex;align-items:center;gap:8px;min-width:0}
.group-width-range output{min-width:34px;text-align:right;font-size:12px;color:var(--secondary)}
.group-width-slider{appearance:none;-webkit-appearance:none;min-height:32px;height:32px;background:transparent;--width-track:color-mix(in srgb,var(--secondary) 25%,var(--control))}
.group-width-slider::-webkit-slider-runnable-track{height:6px;border-radius:99px;background:linear-gradient(to right,var(--accent) 0 var(--width-fill),var(--width-track) var(--width-fill) 100%)}
.group-width-slider::-webkit-slider-thumb{appearance:none;-webkit-appearance:none;width:18px;height:18px;margin-top:-6px;border:1px solid var(--accent-border);border-radius:50%;background:var(--accent);box-shadow:0 1px 4px var(--shadow)}
.group-width-slider::-moz-range-track{height:6px;background:var(--width-track);border-radius:99px}
.group-width-slider::-moz-range-progress{height:6px;background:var(--accent);border-radius:99px}
.group-width-slider::-moz-range-thumb{width:18px;height:18px;border:1px solid var(--accent-border);border-radius:50%;background:var(--accent);box-shadow:0 1px 4px var(--shadow)}
@media(forced-colors:active){.group-width-slider{appearance:auto;-webkit-appearance:auto}}
</style>
