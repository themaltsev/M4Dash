<script setup lang="ts">
const { item, close } = useCPush();
let timer: ReturnType<typeof setTimeout> | undefined;
watch(item, (value) => {
  clearTimeout(timer);
  if (value && (value.timeout ?? 0) > 0) timer = setTimeout(close, value.timeout);
}, { immediate: true });
onBeforeUnmount(() => clearTimeout(timer));
</script>
<template>
  <div class="cpush-host" aria-live="polite">
    <Transition name="cpush">
      <section v-if="item" class="cpush-item glass" :data-tone="item.tone" :role="item.tone === 'error' ? 'alert' : 'status'">
        <div class="cpush-head">
          <span class="cpush-brand"><img src="/logo.png" alt="" width="24" height="24" /> M4DASH</span>
          <button type="button" class="cpush-close" aria-label="Закрыть уведомление" @click="close"><svg width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" aria-hidden="true"><path d="M5 5l14 14M19 5 5 19" /></svg></button>
        </div>
        <div class="cpush-body">
          <DashIcon :name="item.tone === 'success' ? 'check' : 'info'" :size="20" />
          <div><strong>{{ item.title }}</strong><p v-if="item.text">{{ item.text }}</p></div>
        </div>
      </section>
    </Transition>
  </div>
</template>

<style scoped>
.cpush-close{width:40px;height:40px;flex:none;padding:0;color:var(--text);transition:background .18s,border-color .18s,transform .18s}
.cpush-close svg{display:block;width:26px;height:26px;pointer-events:none}
@media(hover:hover) and (pointer:fine){.cpush-close:hover{background:var(--accent-soft);border-color:var(--accent-border)}}
.cpush-close:active{transform:scale(.94)}
@media(max-width:720px),(max-width:1000px) and (pointer:coarse){.cpush-close{width:44px;height:44px}}
@media(prefers-reduced-motion:reduce){.cpush-close{transition:none}}
</style>
