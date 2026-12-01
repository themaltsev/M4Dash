<script setup lang="ts">
defineProps<{ label: string; description?: string }>();
</script>
<template>
  <div class="setting-row">
    <div class="setting-copy">
      <strong>{{ label }}</strong
      ><small v-if="description">{{ description }}</small>
    </div>
    <div class="setting-control"><slot /></div>
  </div>
</template>
