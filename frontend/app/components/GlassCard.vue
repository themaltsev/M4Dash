<script setup lang="ts">
defineProps<{ title: string; icon?: string; subtitle?: string; inlineArt?: boolean; art?: "cpu" | "gpu" | "ram" | "board" | "fan" | "disk" | "network" | "llm" }>();
</script>
<template>
  <section class="glass card tw:min-w-0 tw:relative" :class="{ 'art-card': art }" :data-hardware="art">
    <HardwareArt v-if="art && !inlineArt" :kind="art" />
    <div class="card-head tw:flex tw:items-center tw:gap-[12px] tw:mb-[20px] tw:min-w-0">
      <div v-if="icon" class="icon-box tw:w-[43px] tw:h-[43px] tw:rounded-[13px] tw:grid tw:place-items-center tw:flex-none">
        <DashIcon :name="icon" :size="22" />
      </div>
      <div class="card-heading tw:min-w-0 tw:flex-1">
        <h2>{{ title }}</h2>
        <p v-if="subtitle">{{ subtitle }}</p>
      </div>
      <div class="card-actions tw:flex tw:items-center tw:gap-[9px] tw:flex-wrap tw:justify-end"><slot name="action" /></div>
    </div>
    <slot />
  </section>
</template>
