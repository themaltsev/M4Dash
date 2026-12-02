<script setup lang="ts">
defineProps<{ label: string; description?: string }>();
</script>
<template>
  <div class="setting-row tw:flex tw:items-center tw:justify-between tw:gap-[20px] tw:min-h-[65px] tw:py-[12px] tw:px-0">
    <div class="setting-copy tw:min-w-0 tw:flex-1">
      <strong>{{ label }}</strong
      ><small v-if="description">{{ description }}</small>
    </div>
    <div class="setting-control tw:flex tw:items-center tw:justify-end tw:min-w-0 tw:max-w-[64%] tw:flex-[0_1_auto]"><slot /></div>
  </div>
</template>
