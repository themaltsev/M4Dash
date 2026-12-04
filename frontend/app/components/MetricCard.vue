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
    inline-art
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
    <div class="hero-telemetry">
      <div class="hero-readout">
        <span class="metric-kicker">Загрузка</span>
        <div class="big-number"><MetricValue :value="device?.usage_pct" unit="%" /></div>
        <div class="hero-meter"><ProgressBar :value="device?.usage_pct" /></div>
        <div class="metric-details hero-details">
          <span v-if="device?.detail">{{ device.detail }}</span>
          <span v-if="finite(device?.frequency_mhz)"><MetricValue :value="device?.frequency_mhz" unit="МГц" /></span>
          <span v-if="icon === 'gpu' && finite(device?.used_bytes) && finite(device?.total_bytes) && device.total_bytes > 0">
            VRAM {{ gib(device.used_bytes) }} / {{ gib(device.total_bytes) }} · {{ Math.round(Math.min(100, Math.max(0, device.used_bytes / device.total_bytes * 100))) }}% памяти
          </span>
          <span v-else-if="finite(device?.total_bytes)">{{ gib(device?.used_bytes) }} / {{ gib(device?.total_bytes) }}</span>
        </div>
      </div>
      <div class="hero-art-stage"><HardwareArt v-if="icon === 'cpu' || icon === 'gpu'" :kind="icon" /></div>
    </div>
    <Sparkline
      :values="series" :times="times" unit="%"
      :label="`История ${title}`"
  /></GlassCard>
</template>
