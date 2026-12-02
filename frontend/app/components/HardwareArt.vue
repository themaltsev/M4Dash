<script setup lang="ts">
type ArtKind = "cpu" | "gpu" | "ram" | "board" | "fan" | "disk" | "network" | "llm" | "ribbon";
const props = defineProps<{ kind: ArtKind }>();
const base = useRuntimeConfig().app.baseURL.replace(/\/?$/, "/");
const files = computed(() => {
  if (props.kind === "ribbon") return ["ribbon.svg"];
  // Prefer the new HD PNG assets, including the alternate motherboard name.
  const names = props.kind === "board" ? ["board", "motherboard"] : [props.kind];
  return [...names.map(name => name + ".png"), ...names.map(name => name + ".webp"), "svg/" + props.kind + ".svg"];
});
const attempt = ref(0);
const file = computed(() => files.value[attempt.value]);
const src = computed(() => file.value ? base + "art/" + file.value : undefined);
const raster = computed(() => !!file.value && !file.value.endsWith(".svg"));
watch(() => props.kind, () => { attempt.value = 0; });
function fallback(event: Event) {
  if ((event.currentTarget as HTMLImageElement | null)?.getAttribute("src") !== src.value) return;
  if (attempt.value < files.value.length) attempt.value++;
}
</script>
<template>
  <div class="hardware-art" :data-art="kind" :data-raster="raster ? 'true' : 'false'" aria-hidden="true">
    <img v-if="src" :key="src" :src="src" alt="" width="480" height="240" draggable="false" decoding="async" @error="fallback" />
  </div>
</template>
