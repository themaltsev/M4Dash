<script setup lang="ts">
defineProps<{
  modelValue: "MiB/s" | "MB/s" | "Mbit/s";
  label: string;
  disabled?: boolean;
}>();
const emit = defineEmits<{
  "update:modelValue": [value: "MiB/s" | "MB/s" | "Mbit/s"];
}>();
function change(e: Event) {
  emit(
    "update:modelValue",
    (e.target as HTMLSelectElement).value as "MiB/s" | "MB/s" | "Mbit/s",
  );
}
</script>
<template>
  <select
    class="select compact"
    :aria-label="label"
    :value="modelValue"
    :disabled="disabled"
    @change="change"
  >
    <option>MiB/s</option>
    <option>MB/s</option>
    <option>Mbit/s</option>
  </select>
</template>
