<script setup lang="ts">
import { chartPoints, smoothChartPath } from "~/utils/model";
const props = withDefaults(defineProps<{
  values: number[];
  max?: number;
  min?: number;
  secondary?: number[];
  label?: string;
}>(), { max: 100, min: 0, label: "История показателя" });
const id = useId();
const grain = `${id}-dots`;
const primary = computed(() => smoothChartPath(chartPoints(props.values, props.min, props.max)));
const secondaryPath = computed(() => smoothChartPath(chartPoints(props.secondary ?? [], props.min, props.max)));
const area = computed(() => primary.value ? primary.value + " L320,64 L0,64 Z" : "");
</script>
<template>
  <div class="sparkline tw:h-[64px] tw:relative tw:mt-[16px] tw:overflow-hidden" :aria-label="label" role="img">
    <svg viewBox="0 0 320 64" preserveAspectRatio="none" aria-hidden="true">
      <defs>
        <linearGradient :id="id" x1="0%" y1="0%" x2="0%" y2="100%">
          <stop offset="0%" stop-color="var(--accent)" stop-opacity=".36" />
          <stop offset="100%" stop-color="var(--accent)" stop-opacity="0" />
        </linearGradient>
        <pattern :id="grain" width="5" height="5" patternUnits="userSpaceOnUse"><circle cx="1" cy="1" r=".55" fill="var(--accent)" opacity=".2" /></pattern>
      </defs>
      <path v-for="y in [16,32,48]" :key="y" :d="`M0 ${y}H320`" stroke="var(--border)" stroke-dasharray="2 6" opacity=".7" />
      <path v-if="area" :d="area" :fill="`url(#${id})`" />
      <path v-if="area" :d="area" :fill="`url(#${grain})`" />
      <path v-if="primary" class="spark-glow" :d="primary" fill="none" stroke="var(--accent)" stroke-width="5" stroke-linecap="round" vector-effect="non-scaling-stroke" />
      <path v-if="primary" :d="primary" fill="none" stroke="var(--accent-bright)" stroke-width="1.8" stroke-linecap="round" vector-effect="non-scaling-stroke" />
      <path v-if="secondaryPath" :d="secondaryPath" fill="none" stroke="var(--accent-secondary)" stroke-width="1.3" stroke-dasharray="2 4" stroke-linecap="round" vector-effect="non-scaling-stroke" />
    </svg>
    <span v-if="!primary && !secondaryPath" class="chart-empty tw:absolute tw:inset-0 tw:grid tw:place-items-center tw:text-[11px] tw:text-[color:var(--muted)]">Недостаточно данных</span>
  </div>
</template>
