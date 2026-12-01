<script setup lang="ts">
const props = defineProps<{ kind: "cpu" | "gpu" | "ram" | "board" | "fan" | "disk" | "network" | "llm" | "ribbon" }>();
const base = useRuntimeConfig().app.baseURL.replace(/\/?$/, "/");
const src = computed(() => base + "art/" + props.kind + ".svg");
</script>
<template>
  <div class="hardware-art" :data-art="kind" aria-hidden="true">
    <img :src="src" alt="" width="480" height="240" draggable="false" decoding="async" />
  </div>
</template>
