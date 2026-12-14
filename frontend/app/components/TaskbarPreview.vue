<script setup lang="ts">
import { quantity, gib, rate, phaseLabel, validHex, boardSensorAvailable, finite, fmt, diskTaskbarText } from "~/utils/model";
const { compact = false } = defineProps<{ compact?: boolean }>();
const d = useDash(),
  s = d.snapshot,
  c = d.settings;
// Keep the configured native-widget text color intact. Only the preview
// adapts an unreadable foreground to the current website theme.
function luminance(hex: string) {
  const rgb = [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16) / 255)
    .map(v => v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4);
  return .2126 * rgb[0]! + .7152 * rgb[1]! + .0722 * rgb[2]!;
}
function previewInk(background: string, fallback: string) {
  const selected = c.value.text_color;
  if (!validHex(selected)) return fallback;
  const a = luminance(background), b = luminance(selected);
  return (Math.max(a, b) + .05) / (Math.min(a, b) + .05) >= 4.5 ? selected : fallback;
}
const darkInk = computed(() => previewInk("#101116", "#ebebeb"));
const lightInk = computed(() => previewInk("#e8ebf0", "#252936"));
const stripStyle = computed(() => ({
  gap: "0px",
  "--preview-group-gap": Math.max(1, c.value.column_spacing) + "px",
  "--preview-divider-offset": Math.floor(Math.max(1, c.value.column_spacing) / 2) + "px",
  fontFamily: c.value.font_family,
  fontSize: c.value.font_size + "px",
  "--preview-ink-dark": darkInk.value,
  "--preview-ink-light": lightInk.value,
}));
function metric(id: string) {
  if (!id) return "—";
  const x = s.value;
  const label = c.value.aliases[id] || id;
  const boardSensor = x.motherboard?.sensors.find(m => m.id === id);
  if (boardSensor) {
    return boardSensorAvailable(c.value, id)
      ? `${c.value.aliases[id] || boardSensor.name} ${quantity(boardSensor.value, boardSensor.unit)}`
      : "—";
  }
  switch (id) {
    case "cpu": {
      const parts = [label === "cpu" ? "CPU" : label];
      const frequency = x.cpu?.frequency_mhz;
      if (finite(frequency) && frequency > 0)
        parts.push(frequency >= 1000 ? `${fmt(frequency / 1000, 1)} GHz` : `${fmt(frequency)} MHz`);
      parts.push(quantity(x.cpu?.usage_pct, "%"));
      const temperature = x.cpu?.temperature_c;
      if (finite(temperature)) parts.push(quantity(temperature, "°C"));
      return `${parts[0]}: ${parts.slice(1).join(" ")}`;
    }
    case "gpu": {
      const parts = [`${label === "gpu" ? "GPU" : label}: ${quantity(x.gpu?.usage_pct, "%")}`];
      if (finite(x.gpu?.temperature_c)) parts.push(quantity(x.gpu.temperature_c, "°C"));
      if (finite(x.gpu?.used_bytes) && finite(x.gpu?.total_bytes) && x.gpu.total_bytes > 0) {
        const memoryPct = Math.round(Math.min(100, Math.max(0, x.gpu.used_bytes / x.gpu.total_bytes * 100)));
        parts.push(`${fmt(x.gpu.used_bytes / 1073741824, 1)}/${fmt(x.gpu.total_bytes / 1073741824, 1)} GB ${memoryPct}%`);
      } else if (finite(x.gpu?.used_bytes)) {
        parts.push(`${gib(x.gpu.used_bytes)}`);
      }
      return parts.join(" ");
    }
    case "ram": {
      const parts = [label === "ram" ? x.ram?.detail?.trim() || "RAM" : label];
      const frequency = x.ram?.frequency_mhz;
      if (finite(frequency)) parts.push(frequency >= 1000 ? `${fmt(frequency / 1000, 1)} GHz` : `${fmt(frequency)} MHz`);
      if (finite(x.ram?.used_bytes) && finite(x.ram?.total_bytes))
        parts.push(`${fmt(x.ram.used_bytes / 1073741824, 1)}/${fmt(x.ram.total_bytes / 1073741824, 1)} GB`);
      parts.push(quantity(x.ram?.usage_pct, "%"));
      return parts.join(" ");
    }
    case "llm": {
      const phase = x.llm?.phase;
      const preparingEstimate = phase === "preparing" && !finite(x.llm?.speed_tps) && finite(x.llm?.prefill_last_tps);
      const rate = preparingEstimate ? x.llm?.prefill_last_tps : x.llm?.speed_tps;
      const speed = phase === "idle" ? quantity(0, "t/s", 1) : phase === "decode" || phase === "prefill" || phase === "preparing" ? `${preparingEstimate ? "~" : ""}${quantity(rate, "t/s", 1)}` : "";
      return `LLM ${phaseLabel(phase, c.value.language)} ${speed}`.trim();
    }
    case "network:rx":
      return `↓ ${rate(x.networks.length && x.networks.every((n) => n.rx_bps !== null) ? x.networks.reduce((a, n) => a + (n.rx_bps ?? 0), 0) : null)}`;
    case "network:tx":
      return `↑ ${rate(x.networks.length && x.networks.every((n) => n.tx_bps !== null) ? x.networks.reduce((a, n) => a + (n.tx_bps ?? 0), 0) : null)}`;
    default: {
      const f = x.fans.find((f) => f.id === id);
      if (f)
        return `${c.value.aliases[id] || f.name} ${quantity(f.value, f.unit)}`;
      const disk = x.disks.find(
        (z) => id === z.id || id === `${z.id}:read` || id === `${z.id}:write` || id === `disk:${z.id}:rw`,
      );
      if (disk && id.endsWith(":rw"))
        return diskTaskbarText(disk, c.value.aliases[disk.id] || disk.name, c.value.units[`disk:${disk.id}`] ?? c.value.units[disk.id], c.value.disk_percent_modes?.[disk.id]);
      if (disk)
        return `${c.value.aliases[disk.id] || disk.name} ${rate(id.endsWith(":write") ? disk.write_bps : disk.read_bps, c.value.units[`disk:${disk.id}`] ?? c.value.units[disk.id])}`;
      return `${d.status.value?.metric_options.find((m) => m.id === id)?.label ?? id} —`;
    }
  }
}
</script>
<template>
  <div class="taskbar-preview tw:rounded-[13px] tw:overflow-hidden tw:mt-[10px]" :class="{ 'taskbar-preview--compact': compact }">
    <div v-if="!compact" class="preview-chrome tw:flex tw:gap-[5px] tw:items-center tw:py-[9px] tw:px-[12px]">
      <span /><span /><span /><small
        >Предпросмотр ·
        {{ d.status.value?.platform ?? "Системная панель" }}</small
      >
    </div>
    <div
      class="taskbar-strip tw:flex tw:items-center tw:min-h-[46px] tw:py-[5px] tw:px-[8px] tw:overflow-auto tw:gap-[10px] tw:whitespace-nowrap"
      title="Цвет текста в предпросмотре адаптируется для читаемости; цвет нативного виджета не меняется."
      :style="stripStyle"
    >
      <img :src="'/logo.png'" :width="compact ? 20 : 28" :height="compact ? 20 : 28" alt="" />
      <div v-if="!c.show_taskbar" class="muted">Мониторинг панели выключен</div>
      <template v-else
        ><div
          v-for="g in c.groups"
          :key="g.id"
          class="taskbar-group tw:flex tw:flex-col tw:justify-center tw:gap-[2px] tw:flex-none tw:min-w-0 tw:leading-[1.3]"
          :style="{ '--preview-group-width': g.width + 'px' }"
        >
          <span>{{ metric(g.top) }}</span
          ><span>{{ metric(g.bottom) }}</span>
        </div>
        <span v-if="!c.groups.length">Нет групп</span></template
      >
    </div>
  </div>
</template>

<style>
.taskbar-preview{--preview-bg:#101116;--preview-chrome:#24252d;--preview-caption:#b5b5bf;--preview-dot:#777985;--preview-mark:#ffffff70;--preview-wall:linear-gradient(130deg,#151823,#232630 60%,#14141a);--preview-ink:var(--preview-ink-dark,#ebebeb);background:var(--preview-bg);color:var(--preview-caption)}
.shell[data-theme="light"] .taskbar-preview{--preview-bg:#e8ebf0;--preview-chrome:#dfe3ea;--preview-caption:#505968;--preview-dot:#8993a2;--preview-mark:#596575;--preview-wall:linear-gradient(130deg,#f3f5f8,#e1e8ef 60%,#edf1f6);--preview-ink:var(--preview-ink-light,#252936)}
.taskbar-preview .preview-chrome{background:var(--preview-chrome);border-bottom:1px solid var(--border)}
.taskbar-preview .preview-chrome span{background:var(--preview-dot)}
.taskbar-preview .preview-chrome small{color:var(--preview-caption)}
.taskbar-preview .taskbar-strip{background:var(--preview-bg);color:var(--preview-ink-dark,#ebebeb);border-top:1px solid var(--border)}
.shell[data-theme="light"] .taskbar-preview .taskbar-strip{color:var(--preview-ink-light,#252936)}
.taskbar-preview .taskbar-strip>img{flex:none;object-fit:contain;margin-right:var(--preview-group-gap,16px)}
.taskbar-preview .taskbar-group{
  --preview-group-tail:var(--preview-group-gap,16px);
  position:relative;box-sizing:border-box;
  width:calc(var(--preview-group-width) + var(--preview-group-tail));
  padding-right:var(--preview-group-tail)
}
.taskbar-preview .taskbar-group:last-child{--preview-group-tail:calc(var(--preview-divider-offset,8px) + 1px)}
.taskbar-preview .taskbar-group::after{
  content:"";position:absolute;left:calc(var(--preview-group-width) + var(--preview-divider-offset,8px));
  top:2px;bottom:2px;width:1px;background:#707070;pointer-events:none
}
.taskbar-preview--compact{margin-top:8px;border:1px solid var(--border);border-radius:9px!important}
.taskbar-preview--compact .taskbar-strip{min-height:34px!important;height:38px;padding:3px 6px!important;font-size:10px!important;scrollbar-width:thin}
.taskbar-preview--compact .taskbar-group{line-height:1.15!important;gap:1px!important}
</style>
