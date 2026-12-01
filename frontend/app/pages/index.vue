<script setup lang="ts">
import { finite, fmt, gib, quantity, rate, phaseLabel } from "~/utils/model";
const d = useDash(),
  s = d.snapshot,
  c = d.settings;
const enabled = (id: string) => c.value.enabled[id] !== false;
const setEnabled = (id: string, value: boolean) => {
  c.value.enabled[id] = value;
};
const title = (id: string, fallback: string) => c.value.aliases[id] || fallback;
const unit = (id: string) => c.value.units[id] ?? "MiB/s";
const maxNet = (id: string) =>
  Math.max(
    1,
    ...(d.history.value[`${id}:rx`] ?? []),
    ...(d.history.value[`${id}:tx`] ?? []),
  );
const count = computed(
  () =>
    [
      s.value.cpu,
      s.value.gpu,
      s.value.ram,
      s.value.motherboard,
      ...s.value.fans,
      ...s.value.disks,
      ...s.value.networks,
    ].filter(Boolean).length,
);
</script>
<template>
  <div class="page-heading dashboard-heading">
    <div>
      <div class="eyebrow"><span /> SYSTEM OVERVIEW</div>
      <h1>Датчики <span class="accent-text">и оборудование</span></h1>
      <p>
        Мониторинг системы в реальном времени. Выберите показатели для системной
        панели.
      </p>
    </div>
    <div class="hero-meta">
      <span class="pill"
        ><DashIcon name="monitor" :size="15" />
        {{ d.status.value?.hostname ?? "—" }}</span
      ><span class="pill">{{ count }} датчиков и устройств</span>
    </div>
  </div>
  <div class="bento dashboard-grid">
    <MetricCard
      class="span-6"
      :device="s.cpu"
      :title="title('cpu', 'CPU')"
      icon="cpu"
      :series="d.history.value.cpu ?? []"
      :enabled="enabled('cpu')"
      :disabled="!d.canEdit.value"
      @toggle="setEnabled('cpu', $event)"
    />
    <MetricCard
      class="span-6"
      :device="s.gpu"
      :title="title('gpu', 'GPU')"
      icon="gpu"
      :series="d.history.value.gpu ?? []"
      :enabled="enabled('gpu')"
      :disabled="!d.canEdit.value"
      @toggle="setEnabled('gpu', $event)"
    />
    <GlassCard
      class="span-4"
      :title="title('ram', 'Оперативная память')"
      icon="ram"
      art="ram"
      :subtitle="s.ram?.name ?? 'Нет данных'"
      ><template #action
        ><GlassToggle
          :model-value="enabled('ram')"
          label="Показывать RAM"
          :disabled="!d.canEdit.value || !s.ram"
          @update:model-value="setEnabled('ram', $event)"
      /></template>
      <div class="metric-body">
        <div>
          <span class="muted">Использование</span>
          <div class="big-number">{{ quantity(s.ram?.usage_pct, "%") }}</div>
        </div>
        <div class="metric-details">
          {{ gib(s.ram?.used_bytes) }} / {{ gib(s.ram?.total_bytes) }}
        </div>
      </div>
      <ProgressBar :value="s.ram?.usage_pct" /><Sparkline
        :values="d.history.value.ram ?? []"
        label="История RAM"
    /></GlassCard>
    <GlassCard
      class="span-4"
      :title="title('motherboard', 'Материнская плата')"
      icon="board"
      art="board"
      :subtitle="s.motherboard?.name ?? 'Нет данных'"
      ><template #action
        ><GlassToggle
          :model-value="enabled('motherboard')"
          label="Показывать материнскую плату"
          :disabled="!d.canEdit.value || !s.motherboard"
          @update:model-value="setEnabled('motherboard', $event)"
      /></template>
      <div v-if="s.motherboard?.sensors.length" class="sensor-grid">
        <div v-for="(m, i) in s.motherboard.sensors" :key="m.id" class="sensor-tile">
          <div class="sensor-glyph"><DashIcon :name="['cpu', 'activity', 'board', 'fan'][i % 4] ?? 'board'" :size="18" /></div>
          <div><span>{{ m.name }}</span><strong>{{ quantity(m.value, m.unit) }}</strong></div>
        </div>
      </div>
      <div v-else class="empty">Датчики платы недоступны</div></GlassCard
    >
    <GlassCard
      class="span-4 fans-card"
      title="Вентиляторы"
      icon="fan"
      art="fan"
      :subtitle="`${s.fans.length} обнаружено`"
      ><div v-if="s.fans.length" class="device-list fan-list">
        <div v-for="f in s.fans" :key="f.id" class="device-row">
          <label class="check-label"
            ><input
              type="checkbox"
              :checked="enabled(f.id)"
              :disabled="!d.canEdit.value"
              @change="
                setEnabled(f.id, ($event.target as HTMLInputElement).checked)
              "
            /><span>{{ title(f.id, f.name) }}</span></label
          ><strong class="fan-value" :class="{ muted: f.value === 0 }"><i v-if="finite(f.value)" class="fan-state" :class="{ running: Number(f.value) > 0 }" aria-hidden="true" />{{
            quantity(f.value, f.unit)
          }}</strong>
        </div>
      </div>
      <div v-else class="empty">Нет доступных вентиляторов</div></GlassCard
    >
    <GlassCard
      class="span-6"
      title="Диски"
      icon="disk"
      art="disk"
      :subtitle="`${s.disks.length} устройств`"
      ><div v-if="s.disks.length" class="device-list">
        <div v-for="disk in s.disks" :key="disk.id" class="device-row disk-row">
          <div>
            <label class="check-label"
              ><input
                type="checkbox"
                :checked="enabled(disk.id)"
                :disabled="!d.canEdit.value"
                @change="
                  setEnabled(
                    disk.id,
                    ($event.target as HTMLInputElement).checked,
                  )
                "
              /><strong>{{ title(disk.id, disk.name) }}</strong></label
            ><small>{{ disk.detail }} · {{ gib(disk.total_bytes) }}</small>
          </div>
          <div class="io-values">
            <span>↓ {{ rate(disk.read_bps, unit(disk.id)) }}</span
            ><span>↑ {{ rate(disk.write_bps, unit(disk.id)) }}</span>
          </div>
          <UnitSelect
            :model-value="unit(disk.id)"
            :label="`Единицы ${disk.name}`"
            :disabled="!d.canEdit.value"
            @update:model-value="c.units[disk.id] = $event"
          />
        </div>
      </div>
      <div v-else class="empty">Нет данных о дисках</div></GlassCard
    >
    <GlassCard
      class="span-6"
      title="Сеть"
      icon="network"
      art="network"
      :subtitle="`${s.networks.length} подключений`"
      ><div v-for="net in s.networks" :key="net.id" class="network-block">
        <div class="device-row">
          <label class="check-label"
            ><input
              type="checkbox"
              :checked="enabled(net.id)"
              :disabled="!d.canEdit.value"
              @change="
                setEnabled(net.id, ($event.target as HTMLInputElement).checked)
              "
            /><strong>{{ title(net.id, net.name) }}</strong></label
          ><UnitSelect
            :model-value="unit(net.id)"
            :label="`Единицы ${net.name}`"
            :disabled="!d.canEdit.value"
            @update:model-value="c.units[net.id] = $event"
          />
        </div>
        <div class="network-values">
          <span class="accent-text">↓ {{ rate(net.rx_bps, unit(net.id)) }}</span
          ><span class="info-text">↑ {{ rate(net.tx_bps, unit(net.id)) }}</span>
        </div>
        <Sparkline
          :values="d.history.value[`${net.id}:rx`] ?? []"
          :secondary="d.history.value[`${net.id}:tx`] ?? []"
          :max="maxNet(net.id)"
          label="Скорость сети, общая шкала"
        />
      </div>
      <div v-if="!s.networks.length" class="empty">
        Нет сетевых данных
      </div></GlassCard
    >
    <section class="glass card art-card span-12 llm-summary" data-hardware="llm">
      <div class="card-head llm-title">
        <div class="icon-box"><DashIcon name="brain" :size="22" /></div>
        <div class="card-heading"><h2>Локальная LLM</h2><p>{{ s.llm?.model ?? "Модель не обнаружена" }}</p></div>
      </div>
      <HardwareArt kind="llm" class="llm-inline-art" />
      <div class="llm-mini">
        <div>
          <DashIcon name="activity" :size="21" /><small>Сейчас</small
          ><strong>{{
            s.llm?.phase === "decode" || s.llm?.phase === "prefill"
              ? quantity(s.llm.speed_tps, "t/s", 1)
              : "—"
          }}</strong>
        </div>
        <div>
          <DashIcon name="clock" :size="21" /><small>Последний Decode</small
          ><strong>{{ quantity(s.llm?.decode_last_tps, "t/s", 1) }}</strong>
        </div>
        <div>
          <DashIcon name="layers" :size="21" /><small>Контекст</small
          ><strong
            >{{ fmt(s.llm?.context_used) }} /
            {{ fmt(s.llm?.context_total) }}</strong
          >
        </div>
      </div>
      <div class="llm-controls"><div class="card-actions"><span class="phase" :data-phase="s.llm?.phase ?? 'unknown'"><i />{{ phaseLabel(s.llm?.phase) }}</span
        ><GlassToggle
          :model-value="enabled('llm')"
          label="Показывать LLM"
          :disabled="!d.canEdit.value"
          @update:model-value="setEnabled('llm', $event)"
      /></div>
        <NuxtLink
          class="button secondary"
          :to="{ path: '/llm', query: d.demo.value ? { demo: '1' } : {} }"
          >Подробнее →</NuxtLink
        >
      </div>
    </section>
  </div>
  <details class="glass card aliases-card">
    <summary class="aliases-summary">
      <span class="icon-box"><DashIcon name="settings" :size="22" /></span>
      <span class="card-heading"><strong>Названия датчиков</strong><small>Пользовательские подписи в Dashboard и панели задач</small></span>
      <DashIcon name="chevron-right" :size="20" />
    </summary>
    <div class="alias-grid">
        <label
          v-for="item in [
            { id: 'cpu', name: 'CPU' },
            { id: 'gpu', name: 'GPU' },
            { id: 'ram', name: 'RAM' },
            { id: 'motherboard', name: 'MBR' },
            ...s.fans,
            ...s.disks,
            ...s.networks,
          ]"
          :key="item.id"
          ><span>{{ item.name }}</span
          ><input
            v-model="c.aliases[item.id]"
            :placeholder="item.name"
            :disabled="!d.canEdit.value"
            maxlength="64"
        /></label>
      </div>
  </details>
</template>
