<script setup lang="ts">
import { finite, fmt, gib, quantity, rateValue, boardSensorSelected, summarizeFans, diskUsagePct, type DiskPercentMode } from "~/utils/model";
const d = useDash(),
  s = d.snapshot,
  c = d.settings;
const enabled = (id: string) => c.value.enabled[id] !== false;
const setEnabled = (id: string, value: boolean) => {
  c.value.enabled[id] = value;
};
const title = (id: string, fallback: string) => c.value.aliases[id] || fallback;
const unit = (id: string) => c.value.units[`disk:${id}`] ?? c.value.units[id] ?? "MB/s";
const diskPercentOptions = [
  { value: "used", label: "Занято %" },
  { value: "free", label: "Свободно %" },
] as const;
function setDiskPercentMode(id: string, mode: DiskPercentMode) {
  (c.value.disk_percent_modes ??= {})[id] = mode;
}
const networkTotalUnit = computed(() => unit("network:total"));
const diskAggregateUnit = computed(() => c.value.units["disk:__aggregate__"] ?? "MB/s");
const localDisks = computed(() => s.value.disks.filter(disk => disk.kind !== "network"));
const networkDisks = computed(() => s.value.disks.filter(disk => disk.kind === "network"));
const diskTotal = computed(() => {
  const total = (key: "read_bps" | "write_bps") =>
    localDisks.value.length > 0 && localDisks.value.every(disk => finite(disk[key]))
      ? localDisks.value.reduce((sum, disk) => sum + (disk[key] ?? 0), 0)
      : null;
  return { read_bps: total("read_bps"), write_bps: total("write_bps") };
});
const ramTrendRange = computed(() => {
  const values = (d.history.value.ram ?? []).filter(finite);
  if (values.length < 2) return { min: 0, max: 100 };
  const low = Math.min(...values);
  const high = Math.max(...values);
  const padding = Math.max((high - low) * 0.2, 0.5);
  let min = Math.max(0, Math.floor((low - padding) * 2) / 2);
  let max = Math.min(100, Math.ceil((high + padding) * 2) / 2);
  if (max - min < 1) {
    min = Math.max(0, min - 0.5);
    max = Math.min(100, max + 0.5);
  }
  return { min, max };
});
const networkTotal = computed(() => {
  const total = (key: "rx_bps" | "tx_bps") =>
    s.value.networks.length > 0 && s.value.networks.every(net => finite(net[key]))
      ? s.value.networks.reduce((sum, net) => sum + (net[key] ?? 0), 0)
      : null;
  return { rx_bps: total("rx_bps"), tx_bps: total("tx_bps") };
});
const maxNet = (id: string) =>
  Math.max(
    1,
    ...(d.history.value[`${id}:rx`] ?? []),
    ...(d.history.value[`${id}:tx`] ?? []),
  );
const maxDisk = () => Math.max(
  1,
  ...(d.history.value["disk:total:read"] ?? []),
  ...(d.history.value["disk:total:write"] ?? []),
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
const fanTotals = computed(() => summarizeFans(s.value.fans));
</script>
<template>
  <div class="page-heading dashboard-heading tw:flex tw:items-end tw:justify-between tw:gap-[20px] tw:mb-[24px]">
    <div>
      <div class="eyebrow tw:text-[10px] tw:tracking-[2px] tw:text-[color:var(--muted)] tw:font-bold tw:flex tw:items-center tw:gap-[8px] tw:mb-[8px]"><span /> SYSTEM OVERVIEW</div>
      <h1>Датчики <span class="accent-text">и оборудование</span></h1>
      <p>
        Мониторинг системы в реальном времени. Выберите показатели для системной
        панели.
      </p>
    </div>
    <div class="hero-meta tw:flex tw:items-center tw:gap-[8px] tw:flex-wrap tw:justify-end">
      <span class="pill"
        ><DashIcon name="monitor" :size="15" />
        {{ d.status.value?.hostname ?? "—" }}</span
      ><span class="pill">{{ count }} датчиков и устройств</span>
    </div>
  </div>
  <div class="bento dashboard-grid tw:grid tw:grid-cols-12 tw:gap-[16px] tw:items-stretch">
    <MetricCard
      class="span-6 tw:[grid-column:span_6]"
      :device="s.cpu"
      :title="title('cpu', 'CPU')"
      icon="cpu"
      :series="d.history.value.cpu ?? []" :times="d.historyTimes.value.cpu ?? []"
    />
    <MetricCard
      class="span-6 tw:[grid-column:span_6]"
      :device="s.gpu"
      :title="title('gpu', 'GPU')"
      icon="gpu"
      :series="d.history.value.gpu ?? []" :times="d.historyTimes.value.gpu ?? []"
    />
    <GlassCard
      class="span-4 tw:[grid-column:span_4]"
      :title="title('ram', 'Оперативная память')"
      icon="ram"
      art="ram"
      :subtitle="s.ram?.name ?? 'Нет данных'"
      >
      <div class="metric-body ram-readout">
        <span class="metric-kicker">Использование</span>
        <div class="big-number tw:text-[40px] tw:leading-[1.15] tw:tracking-[-1.4px] tw:font-bold tw:text-[color:var(--text)]"><MetricValue :value="s.ram?.usage_pct" unit="%" /></div>
        <div class="ram-capacity" aria-label="Использовано / всего">
          <strong>{{ finite(s.ram?.used_bytes) ? fmt(s.ram.used_bytes / 1073741824, 1) : "—" }}</strong>
          <span>/ {{ finite(s.ram?.total_bytes) ? gib(s.ram.total_bytes) : "—" }}</span>
        </div>
      </div>
      <ProgressBar :value="s.ram?.usage_pct" /><Sparkline compact
        :values="d.history.value.ram ?? []" :times="d.historyTimes.value.ram ?? []" unit="%"
        :min="ramTrendRange.min" :max="ramTrendRange.max"
        label="История RAM"
    /></GlassCard>
    <GlassCard
      class="span-4 tw:[grid-column:span_4]"
      :title="title('motherboard', 'Материнская плата')"
      icon="board"
      art="board"
      :subtitle="s.motherboard?.name ?? 'Нет данных'"
      >
      <div v-if="s.motherboard?.sensors.length" class="sensor-grid tw:grid tw:grid-cols-2 tw:gap-[9px]">
        <label v-for="(m, i) in s.motherboard.sensors" :key="m.id" class="sensor-tile board-sensor-choice" :class="{ 'sensor-selected': boardSensorSelected(c, m.id) }">
          <span class="sensor-glyph"><DashIcon :name="['cpu', 'activity', 'board', 'fan'][i % 4] ?? 'board'" :size="18" /></span>
          <span class="board-sensor-copy"><span>{{ title(m.id, m.name) }}</span><strong><MetricValue :value="m.value" :unit="m.unit" /></strong></span>
          <input type="checkbox" :checked="boardSensorSelected(c, m.id)" :disabled="!d.canEdit.value || !enabled('motherboard')" :aria-label="`Показывать датчик ${title(m.id, m.name)} в панели задач`" @change="setEnabled(m.id, ($event.target as HTMLInputElement).checked)" />
        </label>
      </div>
      <div v-else class="empty tw:py-[24px] tw:px-[10px] tw:text-center tw:text-[color:var(--muted)] tw:rounded-[12px] tw:text-[13px]">Датчики платы недоступны</div></GlassCard
    >
    <GlassCard
      class="span-4 fans-card tw:[grid-column:span_4]"
      title="Вентиляторы"
      icon="fan"
      art="fan"
      :subtitle="`${s.fans.length} обнаружено`"
      ><template v-if="s.fans.length"><div class="device-list fan-list tw:grid tw:gap-[6px]">
        <div v-for="f in s.fans" :key="f.id" class="device-row tw:flex tw:items-center tw:justify-between tw:gap-[12px] tw:min-w-0 tw:text-[12px]">
          <label class="check-label tw:flex tw:items-center tw:gap-[8px] tw:min-w-0 tw:cursor-pointer"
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
      <div class="fan-overview" aria-label="Состояние вентиляторов">
        <span><i class="fan-state running" aria-hidden="true" /><b>{{ fanTotals.running }}</b> работают</span>
        <span><i class="fan-state" aria-hidden="true" /><b>{{ fanTotals.stopped }}</b> остановлены</span>
        <span v-if="fanTotals.unknown"><b>{{ fanTotals.unknown }}</b> нет данных</span>
      </div></template>
      <div v-else class="empty tw:py-[24px] tw:px-[10px] tw:text-center tw:text-[color:var(--muted)] tw:rounded-[12px] tw:text-[13px]">Нет доступных вентиляторов</div></GlassCard
    >
    <GlassCard
      class="span-6 tw:[grid-column:span_6]"
      title="Диски"
      icon="disk"
      art="disk"
      :subtitle="`${s.disks.length} устройств`"
      ><template v-if="s.disks.length">
      <div class="network-aggregate-head">
        <strong>Суммарная скорость</strong>
        <UnitSelect
          :model-value="diskAggregateUnit"
          label="Единицы суммарной скорости дисков"
          :disabled="!d.canEdit.value"
          @update:model-value="c.units['disk:__aggregate__'] = $event"
        />
      </div>
      <div class="network-values precision-network-readouts disk-total-readouts">
        <div class="net-readout net-rx"><small><span aria-hidden="true">↓</span> Чтение · всего</small><strong><MetricValue :value="rateValue(diskTotal.read_bps, diskAggregateUnit)" :unit="diskAggregateUnit" :digits="2" /></strong></div>
        <div class="net-readout net-tx"><small><span aria-hidden="true">↑</span> Запись · всего</small><strong><MetricValue :value="rateValue(diskTotal.write_bps, diskAggregateUnit)" :unit="diskAggregateUnit" :digits="2" /></strong></div>
      </div>
      <Sparkline
        network
        :values="d.history.value['disk:total:read'] ?? []"
        :secondary="d.history.value['disk:total:write'] ?? []"
        :times="d.historyTimes.value['disk:total:read'] ?? []"
        :secondary-times="d.historyTimes.value['disk:total:write'] ?? []"
        :unit="diskAggregateUnit"
        primary-label="↓ Чтение"
        secondary-label="↑ Запись"
        :max="maxDisk()"
        label="История суммарной скорости чтения и записи всех дисков"
      />
      <h3 class="disk-section-title">Диски системы</h3>
      <div class="device-list disk-device-list tw:grid tw:gap-[6px]">
        <div v-for="disk in localDisks" :key="disk.id" class="device-row disk-row tw:flex tw:items-center tw:justify-between tw:gap-[12px] tw:min-w-0 tw:text-[12px]">
          <div class="disk-identity">
            <label class="check-label tw:flex tw:items-center tw:gap-[8px] tw:min-w-0 tw:cursor-pointer"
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
              /><strong :title="title(disk.id, disk.name)">{{ title(disk.id, disk.name) }}</strong></label
            ><small><template v-if="disk.detail">{{ disk.detail }} · </template>{{ gib(disk.used_bytes) }} / {{ gib(disk.total_bytes) }} · {{ diskUsagePct(disk) === null ? "—%" : fmt(diskUsagePct(disk)) + "%" }}</small>
          </div>
          <div class="io-values tw:grid tw:gap-[3px] tw:text-[color:var(--secondary)] tw:text-[11px] tw:whitespace-nowrap">
            <span class="disk-rate disk-read" aria-label="Чтение"><span class="rate-direction" aria-hidden="true">↓</span><MetricValue :value="rateValue(disk.read_bps, unit(disk.id))" :unit="unit(disk.id)" :digits="2" /></span>
            <span class="disk-rate disk-write" aria-label="Запись"><span class="rate-direction" aria-hidden="true">↑</span><MetricValue :value="rateValue(disk.write_bps, unit(disk.id))" :unit="unit(disk.id)" :digits="2" /></span>
          </div>
          <div class="disk-display-controls">
            <M4Select
              compact
              :model-value="c.disk_percent_modes?.[disk.id] ?? 'used'"
              :options="diskPercentOptions"
              :label="`Процент на панели задач: ${disk.name}`"
              :disabled="!d.canEdit.value"
              @update:model-value="setDiskPercentMode(disk.id, $event)"
            />
            <UnitSelect
              :model-value="unit(disk.id)"
              :label="`Единицы ${disk.name}`"
              :disabled="!d.canEdit.value"
              @update:model-value="c.units[`disk:${disk.id}`] = $event"
            />
          </div>
        </div>
      </div>
      <template v-if="networkDisks.length">
        <h3 class="disk-section-title">Сетевые диски</h3>
        <div class="device-list disk-device-list tw:grid tw:gap-[6px]">
          <div v-for="disk in networkDisks" :key="disk.id" class="device-row disk-row network-disk-row tw:flex tw:items-center tw:justify-between tw:gap-[12px] tw:min-w-0 tw:text-[12px]">
            <div class="disk-identity">
              <label class="check-label tw:flex tw:items-center tw:gap-[8px] tw:min-w-0 tw:cursor-pointer">
                <input type="checkbox" :checked="enabled(disk.id)" :disabled="!d.canEdit.value"
                  @change="setEnabled(disk.id, ($event.target as HTMLInputElement).checked)" />
                <strong>{{ title(disk.id, disk.name) }}</strong>
              </label>
              <small :title="disk.detail ?? ''">{{ disk.detail || 'Сетевой ресурс' }}</small>
              <small>{{ finite(disk.used_bytes) ? gib(disk.used_bytes) : '—' }} / {{ finite(disk.total_bytes) ? gib(disk.total_bytes) : '—' }} · {{ diskUsagePct(disk) === null ? '—%' : fmt(diskUsagePct(disk)) + '%' }}</small>
            </div>
            <span class="muted" title="Скорость SMB не измеряется системным дисковым счётчиком">Скорость недоступна</span>
          </div>
        </div>
      </template>
      </template>
      <div v-else class="empty tw:py-[24px] tw:px-[10px] tw:text-center tw:text-[color:var(--muted)] tw:rounded-[12px] tw:text-[13px]">Нет данных о дисках</div></GlassCard
    >
    <GlassCard
      class="span-6 tw:[grid-column:span_6]"
      title="Сеть"
      icon="network"
      art="network"
      subtitle="Суммарный поток по всем сетевым интерфейсам"
      ><template v-if="s.networks.length">
        <div class="network-aggregate-head">
          <strong>Суммарная скорость</strong>
          <UnitSelect
            :model-value="networkTotalUnit"
            label="Единицы суммарной скорости сети"
            :disabled="!d.canEdit.value"
            @update:model-value="c.units['network:total'] = $event"
          />
        </div>
        <div class="network-values precision-network-readouts">
          <div class="net-readout net-rx"><small><span aria-hidden="true">↓</span> Получено · всего</small><strong><MetricValue :value="rateValue(networkTotal.rx_bps, networkTotalUnit)" :unit="networkTotalUnit" :digits="2" /></strong></div>
          <div class="net-readout net-tx"><small><span aria-hidden="true">↑</span> Отправлено · всего</small><strong><MetricValue :value="rateValue(networkTotal.tx_bps, networkTotalUnit)" :unit="networkTotalUnit" :digits="2" /></strong></div>
        </div>
        <Sparkline network
          :values="d.history.value['network:total:rx'] ?? []"
          :secondary="d.history.value['network:total:tx'] ?? []"
          :times="d.historyTimes.value['network:total:rx'] ?? []"
          :secondary-times="d.historyTimes.value['network:total:tx'] ?? []"
          :unit="networkTotalUnit"
          primary-label="↓ Получено"
          secondary-label="↑ Отправлено"
          :max="maxNet('network:total')"
          label="Суммарная скорость приёма и передачи по всем сетевым интерфейсам"
        />
        <div class="network-interfaces" role="group" aria-label="Интерфейсы и настройки панели задач">
          <h3>Интерфейсы и настройки панели задач</h3>
          <div v-for="net in s.networks" :key="net.id" class="device-row disk-row network-interface-row tw:flex tw:items-center tw:justify-between tw:gap-[12px] tw:min-w-0 tw:text-[12px]">
            <label class="check-label tw:flex tw:items-center tw:gap-[8px] tw:min-w-0 tw:cursor-pointer">
              <input
                type="checkbox"
                :checked="enabled(net.id)"
                :disabled="!d.canEdit.value"
                @change="setEnabled(net.id, ($event.target as HTMLInputElement).checked)"
              />
              <strong>{{ net.name }}</strong>
            </label>
            <div class="io-values tw:grid tw:gap-[3px] tw:text-[color:var(--secondary)] tw:text-[11px] tw:whitespace-nowrap" :aria-label="`Трафик интерфейса ${net.name}`">
              <span class="disk-rate disk-read" aria-label="Получено"><span class="rate-direction" aria-hidden="true">↓</span><MetricValue :value="rateValue(net.rx_bps, unit(net.id))" :unit="unit(net.id)" :digits="2" /></span>
              <span class="disk-rate disk-write" aria-label="Отправлено"><span class="rate-direction" aria-hidden="true">↑</span><MetricValue :value="rateValue(net.tx_bps, unit(net.id))" :unit="unit(net.id)" :digits="2" /></span>
            </div>
            <UnitSelect
              :model-value="unit(net.id)"
              :label="`Единицы ${net.name} на панели задач`"
              :disabled="!d.canEdit.value"
              @update:model-value="c.units[net.id] = $event"
            />
          </div>
        </div>
      </template>
      <div v-if="!s.networks.length" class="empty tw:py-[24px] tw:px-[10px] tw:text-center tw:text-[color:var(--muted)] tw:rounded-[12px] tw:text-[13px]">
        Нет сетевых данных
      </div></GlassCard
    >
  </div>
</template>

<style scoped>

.network-aggregate-head{display:flex;align-items:center;justify-content:space-between;gap:12px;padding-top:4px}
.network-aggregate-head strong{font-size:13px;font-weight:620}
.disk-total-readouts{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:14px;padding:12px 0 9px}
.network-interfaces{display:grid;gap:8px;margin-top:12px;padding-top:10px;border-top:1px solid var(--border)}
.network-interfaces h3{margin-bottom:4px;font-size:12px;font-weight:600;color:var(--secondary)}

/* Optical Glass — isolated to the sensor dashboard. */
.dashboard-grid,.aliases-card,.dashboard-heading{--opt-hot:var(--m4-opt-hot,color-mix(in srgb,var(--accent) 58%,white));--opt-face:var(--m4-opt-face,color-mix(in srgb,var(--surface) 84%,#08080b));--opt-deep:var(--m4-opt-deep,color-mix(in srgb,var(--surface) 46%,#08080b));--opt-silver:var(--m4-opt-silver,#ffffff16);--opt-track-shadow:var(--m4-opt-track-shadow,#0004);--opt-toggle-shadow:var(--m4-opt-toggle-shadow,#0005);--opt-chart-fill:var(--m4-opt-chart-fill,.24);--opt-chart-blur:var(--m4-opt-chart-blur,2px);--opt-chart-glow:var(--m4-opt-chart-glow,calc(var(--glow)*.32));--opt-edge-glow:var(--m4-opt-edge-glow,calc(var(--glow)*.22));--opt-bottom-glow:var(--m4-opt-bottom-glow,calc(var(--glow)*.16))}
.dashboard-heading.page-heading h1{font-size:clamp(30px,2.7vw,43px);font-weight:740}
.dashboard-heading.page-heading p{font-size:14px;line-height:1.5}
.dashboard-heading .hero-meta .pill{padding:8px 13px;background:linear-gradient(145deg,var(--opt-face),var(--opt-deep));box-shadow:inset 0 1px 0 var(--opt-silver)}
.dashboard-grid.bento{gap:14px}
.dashboard-grid :deep(.card.art-card),.aliases-card.glass{border-radius:18px;border-color:var(--border);isolation:isolate;box-shadow:inset 0 1px 0 var(--opt-silver),0 12px 28px -20px var(--shadow)}

.dashboard-grid :deep(.card.art-card::after),.aliases-card::after{content:"";position:absolute;inset:0;z-index:2;border-radius:inherit;pointer-events:none;box-shadow:inset 0 1px 1px var(--opt-silver),inset 0 -1px 0 #ffffff0b;background:radial-gradient(ellipse 14px 44% at 0 28%,rgba(var(--accent-rgb),var(--opt-edge-glow)),transparent),radial-gradient(ellipse 31% 13px at 14% 100%,rgba(var(--accent-rgb),var(--opt-bottom-glow)),transparent),radial-gradient(ellipse 39% 10px at 85% 0,#ffffff22,transparent)}
@supports ((mask-composite:exclude) or (-webkit-mask-composite:xor)){
.dashboard-grid :deep(.card.art-card::before),.aliases-card::before{content:"";position:absolute;inset:0;z-index:2;border-radius:inherit;padding:1px;pointer-events:none;background:radial-gradient(ellipse 14% 50% at 0 28%,var(--opt-hot),transparent),radial-gradient(ellipse 31% 13% at 14% 100%,var(--opt-hot),transparent),radial-gradient(ellipse 40% 8% at 83% 0, #ffffff55,transparent);-webkit-mask:linear-gradient(#fff 0 0) content-box,linear-gradient(#fff 0 0);-webkit-mask-composite:xor;mask-composite:exclude;opacity:calc(.08 + var(--glow)*.36)}
}
.dashboard-grid :deep(.card.art-card[data-hardware]>.hardware-art[data-raster=true] img){filter:var(--logo-tint,hue-rotate(0deg)) contrast(1.045);mask-image:radial-gradient(ellipse closest-side,#000 43%,#000e 63%,#0008 82%,transparent);-webkit-mask-image:radial-gradient(ellipse closest-side,#000 43%,#000e 63%,#0008 82%,transparent)}
.dashboard-grid :deep(.card.art-card[data-hardware=cpu]){--art-w:48%;--art-r:18%;--art-y:34%}
.dashboard-grid :deep(.card.art-card[data-hardware=gpu]){--art-w:53%;--art-r:13%;--art-y:33%}
.dashboard-grid :deep(.card.art-card[data-hardware=ram]){--art-w:51%;--art-r:2%}
.dashboard-grid :deep(.card.art-card[data-hardware=board]){--art-alpha:.24}
.dashboard-grid :deep(.card.art-card[data-hardware=fan]){--art-w:53%;--art-y:18%}
.dashboard-grid :deep(.card.art-card[data-hardware=disk]){--art-w:44%;--art-r:3%}
.dashboard-grid :deep(.card.art-card[data-hardware=network]){--art-w:48%;--art-y:15%}
.dashboard-grid :deep(.card.art-card .card-heading h2){font-size:18px;font-weight:650;letter-spacing:-.2px}
.dashboard-grid :deep(.card.art-card .card-heading p){font-size:13.5px;line-height:1.45;color:var(--secondary)}
.dashboard-grid :deep(.card.art-card .icon-box),.aliases-card .icon-box{width:46px;height:46px;border-radius:12px;background:radial-gradient(ellipse at 50% 0,rgba(var(--accent-rgb),.19),transparent 75%),linear-gradient(145deg,var(--opt-face),var(--opt-deep));box-shadow:inset 0 1px 1px var(--opt-silver),inset 0 0 14px rgba(var(--accent-rgb),.10),0 4px 12px -8px var(--shadow)}
.dashboard-grid :deep(.card.art-card .big-number){font-size:clamp(40px,3.25vw,49px);font-weight:680;letter-spacing:-1.7px}
.dashboard-grid :deep(.card.art-card .metric-details){font-size:13px;line-height:1.55}
.dashboard-grid :deep(.card.art-card .progress){height:7px;background:linear-gradient(180deg,var(--opt-deep),var(--opt-face));box-shadow:inset 0 2px 4px var(--opt-track-shadow)}
.dashboard-grid :deep(.card.art-card .progress>div){background:linear-gradient(180deg,#ffffff23,transparent 65%),linear-gradient(90deg,var(--accent),var(--opt-hot));box-shadow:inset 0 1px 0 #ffffff38}
.dashboard-grid :deep(.card.art-card .sparkline){height:65px}
.dashboard-grid :deep(.card.art-card .spark-glow){filter:blur(var(--opt-chart-blur));opacity:var(--opt-chart-glow)}
.dashboard-grid :deep(.sparkline stop:first-child){stop-opacity:var(--opt-chart-fill)}
.dashboard-grid :deep(.sparkline path[stroke-width="1.8"]){stroke:var(--opt-hot);filter:drop-shadow(0 0 2px rgba(var(--accent-rgb),calc(var(--glow)*.22)))}
.dashboard-grid :deep(.card.art-card .temperature),.dashboard-grid .phase{background:linear-gradient(145deg,var(--opt-face),var(--opt-deep));box-shadow:inset 0 1px 0 var(--opt-silver);font-size:12px}
.dashboard-grid :deep(.card.art-card .toggle){background:linear-gradient(180deg,var(--opt-deep),var(--opt-face));box-shadow:inset 0 1px 4px var(--opt-toggle-shadow)}
.dashboard-grid :deep(.card.art-card .toggle.on){background:linear-gradient(180deg,var(--opt-hot),var(--accent) 75%);box-shadow:inset 0 1px 0 #ffffff66,0 0 12px rgba(var(--accent-rgb),calc(var(--glow)*.14))}
.dashboard-grid :deep(.toggle span){box-shadow:0 1px 3px #0006,inset 0 1px 1px #ffffff33}
/* The global M4Proxy checkbox style owns size, color and animation. */
.dashboard-grid :deep(.card.art-card .board-sensor-choice){display:grid;grid-template-columns:20px minmax(0,1fr) 20px;gap:7px;align-items:center;cursor:pointer;min-height:62px;padding:9px}
.dashboard-grid :deep(.board-sensor-choice .sensor-glyph){width:20px;height:24px;color:var(--accent-bright);display:grid;place-items:center}
.dashboard-grid :deep(.board-sensor-choice .board-sensor-copy){min-width:0;display:block}
.dashboard-grid :deep(.board-sensor-choice .board-sensor-copy strong){white-space:nowrap;font-size:18px}
.dashboard-grid :deep(.board-sensor-choice.sensor-selected){border-color:color-mix(in srgb,var(--accent) 35%,var(--border))}
.dashboard-grid :deep(.board-sensor-choice:has(input:disabled)){cursor:default}
@media(max-width:380px){.dashboard-grid :deep(.card.art-card .board-sensor-choice){grid-template-columns:minmax(0,1fr) 20px;gap:5px}.dashboard-grid :deep(.board-sensor-choice .sensor-glyph){display:none}}

.dashboard-grid :deep(.card.art-card select.compact){min-width:76px;font-size:12px;background:linear-gradient(145deg,var(--opt-face),var(--opt-deep));box-shadow:inset 0 1px 0 var(--opt-silver)}
.dashboard-grid :deep(.card.art-card .sensor-tile){background:radial-gradient(ellipse at 0 0,rgba(var(--accent-rgb),.09),transparent 75%),linear-gradient(145deg,var(--opt-face),var(--opt-deep));box-shadow:inset 0 1px 0 var(--opt-silver),0 3px 9px -6px var(--shadow)}
.dashboard-grid :deep(.card.art-card .sensor-tile strong){font-size:20px;font-weight:700}
.dashboard-grid :deep(.card.art-card .board-sensor-copy > span){font-size:12px}
.dashboard-grid :deep(.card.art-card .device-row){font-size:14px}
.dashboard-grid :deep(.card.art-card .disk-row){display:grid;grid-template-columns:minmax(0,1fr) auto auto;gap:8px}
.dashboard-grid :deep(.card.art-card .disk-row small){font-size:12px}
.dashboard-grid :deep(.card.art-card .io-values){font-size:12px}
.dashboard-grid :deep(.card.art-card .network-values){font-size:15px}
.dashboard-grid .network-values .info-text{color:var(--text)}
.aliases-card.glass>.aliases-summary{min-height:74px}
.aliases-card .aliases-summary .card-heading strong{font-size:17px}
@media(min-width:1160px) and (pointer:fine){
.dashboard-grid :deep(.card.art-card[data-hardware=cpu]),.dashboard-grid :deep(.card.art-card[data-hardware=gpu]){min-height:245px}
.dashboard-grid :deep(.card.art-card[data-hardware=ram]),.dashboard-grid :deep(.card.art-card[data-hardware=board]),.dashboard-grid :deep(.card.art-card[data-hardware=fan]){min-height:205px}
.dashboard-grid :deep(.card.art-card[data-hardware=ram] .sparkline){height:24px}
.dashboard-grid :deep(.card.art-card[data-hardware=disk]),.dashboard-grid :deep(.card.art-card[data-hardware=network]){min-height:230px}
}
@media(max-width:1390px){.dashboard-grid :deep(.card.art-card .card-heading h2){font-size:16px}.dashboard-grid :deep(.card.art-card .card-heading p){font-size:13px}.dashboard-grid :deep(.card.art-card .icon-box){width:40px;height:40px}}
@media(max-width:720px),(max-width:1000px) and (pointer:coarse){.dashboard-heading.page-heading h1{font-size:29px}.dashboard-grid :deep(.card.art-card .icon-box){width:36px;height:36px}.dashboard-grid :deep(.card.art-card .card-head){gap:8px}.dashboard-grid :deep(.card.art-card .temperature){font-size:11px;padding:4px 6px}.dashboard-grid :deep(.card.art-card .metric-details){font-size:12px}.dashboard-grid :deep(.card.art-card .sparkline){height:54px}.dashboard-grid :deep(.card.art-card[data-hardware=cpu]),.dashboard-grid :deep(.card.art-card[data-hardware=gpu]){--art-w:58%;--art-r:0%;--art-alpha:.64}.dashboard-grid :deep(.card.art-card .disk-row small){margin-left:0}.dashboard-grid :deep(.card.art-card select.compact){min-width:65px;padding-left:7px}}
@media(max-width:380px){.dashboard-grid :deep(.card.art-card .disk-row){grid-template-columns:minmax(0,1fr) auto}.dashboard-grid :deep(.card.art-card .disk-row .io-values){grid-row:2;grid-column:1/-1;display:flex;flex-wrap:wrap;gap:12px}}
@media(prefers-reduced-transparency:reduce),print{.dashboard-grid :deep(.card.art-card::before),.dashboard-grid :deep(.card.art-card::after),.aliases-card::before,.aliases-card::after{display:none!important}.dashboard-grid :deep(.card.art-card),.aliases-card.glass{background:var(--surface)!important;box-shadow:none}}

</style>

<style scoped>
/* Adapt to the disk list's actual width, not the outer window.
   Keep the selectors aligned across disks regardless of the selected label. */
.disk-device-list{container:disk-items / inline-size}
.dashboard-grid :deep(.card.art-card[data-hardware="disk"]) .disk-device-list > .disk-row{
  display:grid;
  grid-template-columns:minmax(0,1fr) max-content;
  grid-template-areas:"info rates" "controls controls";
  align-items:center;
  gap:6px 8px;
  min-width:0;
}
.dashboard-grid .disk-device-list > .disk-row > .disk-identity{grid-area:info;min-width:0}
.disk-identity .check-label strong{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.disk-identity small{margin-left:0;overflow-wrap:anywhere;line-height:1.35;font-size:11px}
.dashboard-grid :deep(.card.art-card[data-hardware="disk"]) .disk-device-list > .disk-row > .io-values{
  grid-area:rates;grid-row:auto;grid-column:auto;display:grid;justify-items:end;gap:3px
}
.disk-display-controls{
  grid-area:controls;display:grid;grid-template-columns:repeat(2,minmax(0,1fr));
  align-items:center;gap:5px;min-width:0;max-width:100%
}
.disk-display-controls :deep(.m4-select){
  width:100%;min-width:0;max-width:100%;gap:4px;padding-inline:7px;box-sizing:border-box
}
.disk-display-controls :deep(.m4-select > svg){flex:none;width:12px;height:12px}
@container disk-items (min-width:340px){
  .dashboard-grid :deep(.card.art-card[data-hardware="disk"]) .disk-device-list > .disk-row{
    grid-template-columns:minmax(0,1fr) max-content 108px;
    grid-template-areas:"info rates controls";
    gap:6px 8px
  }
  .disk-display-controls{grid-template-columns:minmax(0,1fr);gap:4px}
}
@container disk-items (min-width:440px){
  .dashboard-grid :deep(.card.art-card[data-hardware="disk"]) .disk-device-list > .disk-row{
    grid-template-columns:minmax(0,1fr) max-content max-content;
    grid-template-areas:"info rates controls";
    gap:8px
  }
  .disk-display-controls{grid-template-columns:104px 76px;gap:5px}
}
@container disk-items (min-width:520px){
  .disk-display-controls{grid-template-columns:112px 86px;gap:6px}
  .disk-identity small{margin-left:25px}
}
@media (pointer:fine){
  .disk-display-controls :deep(.m4-select){height:28px;min-height:28px}
}
</style>

<style scoped>
/* RAM part numbers: distinct models appear on separate lines. */
.dashboard-grid :deep(.card.art-card:has(.ram-readout) .card-heading p){white-space:pre-line;overflow-wrap:anywhere}
</style>

<style scoped>
.disk-section-title{font-size:13px;font-weight:650;color:var(--secondary);margin:18px 0 10px}
.network-disk-row .disk-identity{min-width:0;overflow-wrap:anywhere}
.network-disk-row .disk-identity small{display:block;overflow-wrap:anywhere}
.network-disk-row>.muted{font-size:11px;flex:none}
</style>
