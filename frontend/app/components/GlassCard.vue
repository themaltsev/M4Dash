<script setup lang="ts">
defineProps<{ title: string; icon?: string; subtitle?: string }>();
</script>
<template>
  <section class="glass card">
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
