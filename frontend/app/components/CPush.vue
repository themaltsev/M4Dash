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
  <div class="cpush-host tw:fixed tw:z-[1000] tw:top-[max(16px,env(safe-area-inset-top))] tw:right-[16px] tw:w-[min(360px,calc(100vw_-_32px))] tw:pointer-events-none" aria-live="polite">
    <Transition name="cpush">
      <section v-if="item" class="cpush-item glass" :data-tone="item.tone" :role="item.tone === 'error' ? 'alert' : 'status'">
        <div class="cpush-head tw:flex tw:items-center tw:justify-between tw:gap-[12px] tw:mb-[8px]">
          <span class="cpush-brand tw:flex tw:items-center tw:gap-[8px] tw:text-[color:var(--accent-bright)] tw:text-[11px] tw:font-[750] tw:tracking-[1px]"><img :src="'/logo.svg'" alt="" width="24" height="24" /> M4DASH</span>
          <button type="button" class="cpush-close" aria-label="Закрыть уведомление" @click="close"><svg width="21" height="21" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" aria-hidden="true"><path d="M5 5l14 14M19 5 5 19" /></svg></button>
        </div>
        <div class="cpush-body tw:flex tw:items-start tw:gap-[10px]">
          <DashIcon :name="item.tone === 'success' ? 'check' : 'info'" :size="20" />
          <div><strong>{{ item.title }}</strong><p v-if="item.text">{{ item.text }}</p></div>
        </div>
      </section>
    </Transition>
  </div>
</template>

<style scoped>
.cpush-close{width:32px;height:32px;flex:none;padding:0;color:var(--text);transition:background .18s,border-color .18s,transform .18s}
.cpush-close svg{display:block;width:21px;height:21px;pointer-events:none}
@media(hover:hover) and (pointer:fine){.cpush-close:hover{background:var(--accent-soft);border-color:var(--accent-border)}}
.cpush-close:active{transform:scale(.94)}
@media(max-width:720px),(max-width:1000px) and (pointer:coarse){.cpush-close{width:36px;height:36px}.cpush-close svg{width:23.4px;height:23.4px}}
@media(prefers-reduced-motion:reduce){.cpush-close{transition:none}}
</style>
