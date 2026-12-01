<script setup lang="ts">
import { fmt, quantity, gib, rate, phaseLabel } from "~/utils/model";
const d = useDash(),
  s = d.snapshot,
  c = d.settings;
function metric(id: string) {
  if (!id) return "—";
  const x = s.value;
  const label = c.value.aliases[id] || id;
  switch (id) {
    case "cpu":
      return `${label === "cpu" ? "CPU" : label} ${quantity(x.cpu?.usage_pct, "%")} ${quantity(x.cpu?.temperature_c, "°C")}`;
    case "gpu":
      return `${label === "gpu" ? "GPU" : label} ${quantity(x.gpu?.usage_pct, "%")} ${gib(x.gpu?.used_bytes)}`;
    case "ram":
      return `RAM ${quantity(x.ram?.usage_pct, "%")}`;
    case "llm":
      return `LLM ${phaseLabel(x.llm?.phase)} ${x.llm?.phase === "decode" || x.llm?.phase === "prefill" ? quantity(x.llm.speed_tps, "t/s", 1) : ""}`;
    case "network:rx":
      return `↓ ${rate(x.networks.length && x.networks.every((n) => n.rx_bps !== null) ? x.networks.reduce((a, n) => a + (n.rx_bps ?? 0), 0) : null)}`;
    case "network:tx":
      return `↑ ${rate(x.networks.length && x.networks.every((n) => n.tx_bps !== null) ? x.networks.reduce((a, n) => a + (n.tx_bps ?? 0), 0) : null)}`;
    default: {
      const f = x.fans.find((f) => f.id === id);
      if (f)
        return `${c.value.aliases[id] || f.name} ${quantity(f.value, f.unit)}`;
      const disk = x.disks.find(
        (z) => id === z.id || id === `${z.id}:read` || id === `${z.id}:write`,
      );
      if (disk)
        return `${c.value.aliases[disk.id] || disk.name} ${rate(id.endsWith(":write") ? disk.write_bps : disk.read_bps, c.value.units[disk.id])}`;
      return `${d.status.value?.metric_options.find((m) => m.id === id)?.label ?? id} —`;
    }
  }
}
</script>
<template>
  <div class="taskbar-preview">
    <div class="preview-chrome">
      <span /><span /><span /><small
        >Предпросмотр ·
        {{ d.status.value?.platform ?? "Системная панель" }}</small
      >
    </div>
    <div class="preview-desktop">
      <div class="preview-mark">
        <DashIcon name="monitor" :size="30" /> M4Dash
      </div>
    </div>
    <div
      class="taskbar-strip"
      :style="{
        gap: c.column_spacing + 'px',
        fontFamily: c.font_family,
        fontSize: c.font_size + 'px',
        color: c.text_color,
      }"
    >
      <img src="/logo.png" width="28" height="28" alt="" />
      <div v-if="!c.show_taskbar" class="muted">Мониторинг панели выключен</div>
      <template v-else
        ><div
          v-for="g in c.groups"
          :key="g.id"
          class="taskbar-group"
          :style="{ width: g.width + 'px' }"
        >
          <span>{{ metric(g.top) }}</span
          ><span>{{ metric(g.bottom) }}</span>
        </div>
        <span v-if="!c.groups.length">Нет групп</span></template
      >
    </div>
  </div>
</template>
