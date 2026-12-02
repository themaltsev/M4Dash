<script setup lang="ts">
import { finite, clamp } from "~/utils/model";
defineProps<{ value: number | null | undefined; label?: string }>();
</script>
<template>
  <div
    class="progress tw:h-[7px] tw:rounded-[8px] tw:overflow-hidden"
    :role="finite(value) ? 'progressbar' : undefined"
    :aria-label="label ?? 'Загрузка'"
    :aria-valuemin="0"
    :aria-valuemax="100"
    :aria-valuenow="finite(value) ? clamp(value, 0, 100) : undefined"
  >
    <div v-if="finite(value)" :style="{ width: clamp(value, 0, 100) + '%' }" />
  </div>
</template>
