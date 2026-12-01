<script setup lang="ts">
import { chartPoints } from "~/utils/model";
const props = withDefaults(
  defineProps<{
    values: number[];
    max?: number;
    min?: number;
    secondary?: number[];
    label?: string;
  }>(),
  { max: 100, min: 0, label: "История показателя" },
);
const id = useId();
const pts = computed(() => chartPoints(props.values, props.min, props.max));
const second = computed(() =>
  chartPoints(props.secondary ?? [], props.min, props.max),
);
</script>
<template>
  <div class="sparkline" :aria-label="label" role="img">
    <svg viewBox="0 0 320 64" preserveAspectRatio="none" aria-hidden="true">
      <defs>
        <linearGradient :id="id" x1="0" y1="0" x2="0%" y2="100%">
          <stop offset="0%" stop-color="var(--accent)" stop-opacity=".18" />
          <stop offset="100%" stop-color="var(--accent)" stop-opacity="0" />
        </linearGradient>
      </defs>
      <path
        v-for="y in [16, 32, 48]"
        :key="y"
        :d="`M0 ${y}H320`"
        stroke="var(--border)"
        stroke-dasharray="3 5"
      />
      <polygon
        v-if="pts"
        :points="`0,64 ${pts} 320,64`"
        :fill="`url(#${id})`"
      />
      <polyline
        v-if="pts"
        :points="pts"
        fill="none"
        stroke="var(--accent)"
        stroke-width="1.8"
        stroke-linejoin="round"
        vector-effect="non-scaling-stroke"
      />
      <polyline
        v-if="second"
        :points="second"
        fill="none"
        stroke="var(--accent-secondary)"
        stroke-dasharray="4 3"
        stroke-width="1.4"
        stroke-linejoin="round"
        vector-effect="non-scaling-stroke"
      /></svg
    ><span v-if="!pts && !second" class="chart-empty">Недостаточно данных</span>
  </div>
</template>
