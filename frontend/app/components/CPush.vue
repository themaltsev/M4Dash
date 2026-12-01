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
          <button type="button" class="cpush-close" aria-label="Закрыть уведомление" @click="close">×</button>
        </div>
        <div class="cpush-body">
          <DashIcon :name="item.tone === 'success' ? 'check' : 'info'" :size="20" />
          <div><strong>{{ item.title }}</strong><p v-if="item.text">{{ item.text }}</p></div>
        </div>
      </section>
    </Transition>
  </div>
</template>
