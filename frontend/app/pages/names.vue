<script setup lang="ts">
const d = useDash();
const s = d.snapshot;
const c = d.settings;
const aliasGroups = computed(() => [
  { label: "Процессоры и память", icon: "cpu", items: [{ id: "cpu", name: "CPU" }, { id: "gpu", name: "GPU" }, { id: "ram", name: "RAM" }] },
  { label: "Накопители", icon: "disk", items: s.value.disks },
  { label: "Материнская плата", icon: "board", items: [{ id: "motherboard", name: "MBR" }, ...(s.value.motherboard?.sensors ?? [])] },
  { label: "Вентиляторы", icon: "fan", items: s.value.fans },
].filter(group => group.items.length));
const aliasCount = computed(() => {
  const ids = new Set(aliasGroups.value.flatMap(group => group.items.map(item => item.id)));
  return [...ids].filter(id => (c.value.aliases[id] ?? "").trim().length > 0).length;
});
</script>

<template>
  <div class="page-heading tw:flex tw:items-end tw:justify-between tw:gap-[20px] tw:mb-[24px]">
    <div>
      <div class="eyebrow tw:text-[10px] tw:tracking-[2px] tw:text-[color:var(--muted)] tw:font-bold tw:flex tw:items-center tw:gap-[8px] tw:mb-[8px]"><span /> PERSONALIZATION</div>
      <h1>Названия <span class="accent-text">датчиков</span></h1>
      <p>Пользовательские подписи в Dashboard и панели задач.</p>
    </div>
    <span class="alias-count" :aria-label="'Настроено названий: '+aliasCount"><strong>{{ aliasCount }}</strong><span>настроено</span></span>
  </div>
  <div class="signature-alias-groups names-alias-groups">
    <section v-for="group in aliasGroups" :key="group.label" class="signature-alias-group">
      <h3><DashIcon :name="group.icon" :size="16" />{{ group.label }} <small>{{ group.items.length }}</small></h3>
      <label v-for="item in group.items" :key="item.id" class="signature-alias-row">
        <span :title="item.name">{{ item.name }}</span>
        <input v-model="c.aliases[item.id]" :placeholder="item.name" :disabled="!d.canEdit.value" :aria-label="'Название: '+item.name" maxlength="64" />
        <button type="button" class="alias-reset" :disabled="!d.canEdit.value || !c.aliases[item.id]" :aria-label="'Сбросить название: '+item.name" title="Вернуть исходное название" @click="delete c.aliases[item.id]">↺</button>
      </label>
    </section>
    <div v-if="!aliasGroups.length" class="empty tw:col-span-full tw:py-[24px] tw:px-[10px] tw:text-center tw:text-[color:var(--muted)] tw:rounded-[12px] tw:text-[13px]">Подключите датчики, чтобы настроить их названия.</div>
  </div>
</template>

<style scoped>
.names-alias-groups{padding:0}
</style>
