<script setup lang="ts">
defineProps<{ title: string; icon?: string; subtitle?: string; art?: "cpu" | "gpu" | "ram" | "board" | "fan" | "disk" | "network" | "llm" }>();
</script>
<template>
  <section class="glass card" :class="{ 'art-card': art }" :data-hardware="art">
    <HardwareArt v-if="art" :kind="art" />
    <div class="card-head">
      <div v-if="icon" class="icon-box">
        <DashIcon :name="icon" :size="22" />
      </div>
      <div class="card-heading">
        <h2>{{ title }}</h2>
        <p v-if="subtitle">{{ subtitle }}</p>
      </div>
      <div class="card-actions"><slot name="action" /></div>
    </div>
    <slot />
  </section>
</template>
