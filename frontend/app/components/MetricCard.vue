<script setup lang="ts">
import { gib, finite, type Device } from "~/utils/model";
const props = defineProps<{
  device: Device | null;
  title: string;
  icon: string;
  series: number[];
  times?: number[];
  enabled: boolean;
  disabled?: boolean;
}>();
const emit = defineEmits<{ toggle: [value: boolean] }>();
</script>
<template>
  <GlassCard
    class="signature-hero"
    :title="title"
    :icon="icon"
    :art="icon === 'cpu' || icon === 'gpu' ? icon : undefined"
    :subtitle="device?.name ?? 'Нет данных'"
    ><template #action
      ><span v-if="finite(device?.temperature_c)" class="temperature"><DashIcon name="thermometer" :size="14" /><MetricValue :value="device?.temperature_c" unit="°C" /></span
      ><GlassToggle
        :model-value="enabled"
        :disabled="disabled || !device"
        :label="`Показывать ${title}`"
        @update:model-value="emit('toggle', $event)"
    /></template>
    <div class="metric-body tw:flex tw:items-end tw:justify-between tw:gap-[12px] tw:[margin:0_0_13px]">
      <div>
        <span class="metric-kicker">Загрузка</span>
        <div class="big-number tw:text-[40px] tw:leading-[1.15] tw:tracking-[-1.4px] tw:font-bold tw:text-[color:var(--text)]"><MetricValue :value="device?.usage_pct" unit="%" /></div>
      </div>
      <div class="metric-details tw:grid tw:gap-[4px] tw:text-[color:var(--secondary)] tw:text-[12px] tw:text-right tw:max-w-[60%] tw:[overflow-wrap:anywhere]">
        <span v-if="device?.detail">{{ device.detail }}</span
        ><span v-if="finite(device?.frequency_mhz)"><MetricValue :value="device?.frequency_mhz" unit="МГц" /></span
        ><span v-if="finite(device?.total_bytes)"
          >{{ gib(device?.used_bytes) }} / {{ gib(device?.total_bytes) }}</span
        >
      </div>
    </div>
    <ProgressBar :value="device?.usage_pct" /><Sparkline
      :values="series" :times="times" unit="%"
      :label="`История ${title}`"
  /></GlassCard>
</template>
