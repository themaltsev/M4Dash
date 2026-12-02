<script setup lang="ts">
type Unit = "MiB/s" | "MB/s" | "Mbit/s";
defineProps<{ modelValue: Unit; label: string; disabled?: boolean }>();
const emit = defineEmits<{ "update:modelValue": [value: Unit] }>();
const options = [
  { value: "MiB/s", label: "MiB/s" },
  { value: "MB/s", label: "MB/s" },
  { value: "Mbit/s", label: "Mbit/s" },
] as const;
</script>
<template>
  <M4Select compact :model-value="modelValue" :options="options" :label="label" :disabled="disabled" @update:model-value="emit('update:modelValue', $event)" />
</template>
