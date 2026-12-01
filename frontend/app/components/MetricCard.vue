<script setup lang="ts">
import { quantity, gib, finite, type Device } from "~/utils/model";
const props = defineProps<{
  device: Device | null;
  title: string;
  icon: string;
  series: number[];
  enabled: boolean;
  disabled?: boolean;
}>();
const emit = defineEmits<{ toggle: [value: boolean] }>();
</script>
<template>
  <GlassCard
    :title="title"
    :icon="icon"
    :art="icon === 'cpu' || icon === 'gpu' ? icon : undefined"
    :subtitle="device?.name ?? 'Нет данных'"
    ><template #action
      ><span v-if="finite(device?.temperature_c)" class="temperature"><DashIcon name="thermometer" :size="14" />{{
        quantity(device?.temperature_c, "°C")
      }}</span
      ><GlassToggle
        :model-value="enabled"
        :disabled="disabled || !device"
        :label="`Показывать ${title}`"
        @update:model-value="emit('toggle', $event)"
    /></template>
    <div class="metric-body">
      <div>
        <span class="muted">Загрузка</span>
        <div class="big-number">{{ quantity(device?.usage_pct, "%") }}</div>
      </div>
      <div class="metric-details">
        <span v-if="device?.detail">{{ device.detail }}</span
        ><span v-if="finite(device?.frequency_mhz)">{{
          quantity(device?.frequency_mhz, "МГц")
        }}</span
        ><span v-if="finite(device?.total_bytes)"
          >{{ gib(device?.used_bytes) }} / {{ gib(device?.total_bytes) }}</span
        >
      </div>
    </div>
    <ProgressBar :value="device?.usage_pct" /><Sparkline
      :values="series"
      :label="`История ${title}`"
  /></GlassCard>
</template>
