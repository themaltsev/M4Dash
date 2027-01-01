<script setup lang="ts">
import { demoSettings, demoSnapshot, demoStatus } from "~/utils/demo";
import { readBrowserAppearance, writeBrowserAppearance } from "~/utils/appearanceStorage";
import { clamp, onAccent, validHex, presets, accentLogoFilter } from "~/utils/model";
const d = useDash(),
  route = useRoute();
// The public /m4dash/ deployment is a synthetic preview, not a Rust client.
const baseURL = useRuntimeConfig().app.baseURL;
const hostedDemo = baseURL === "/m4dash/";
const initialDemo = hostedDemo || route.query.demo === "1";
// Restore before the first Vue render. The agent still owns live settings.
const cachedAppearance = import.meta.client ? readBrowserAppearance(initialDemo) : null;
if (cachedAppearance && !d.ready.value) {
  Object.assign(d.settings.value, cachedAppearance);
  Object.assign(d.saved.value, cachedAppearance);
}
const sounds = useUiSounds();
let removeSounds: (() => void) | undefined;
const AUTOSAVE_INTERVAL_MS = 140;
let autoSaveTimer: ReturnType<typeof setTimeout> | undefined;
let lastAutoSaveAt = 0;
function cancelSettingsAutoSave() {
  if (autoSaveTimer) clearTimeout(autoSaveTimer);
  autoSaveTimer = undefined;
}
function scheduleSettingsAutoSave() {
  if (!import.meta.client || !d.canEdit.value || !d.dirty.value) return;
  cancelSettingsAutoSave();
  const delay = Math.max(0, AUTOSAVE_INTERVAL_MS - (Date.now() - lastAutoSaveAt));
  autoSaveTimer = setTimeout(() => {
    autoSaveTimer = undefined;
    if (!d.canEdit.value || !d.dirty.value) return;
    lastAutoSaveAt = Date.now();
    void d.save({ quiet: true });
  }, delay);
}
watch(() => JSON.stringify(d.settings.value), (current, previous) => {
  if (current !== previous) scheduleSettingsAutoSave();
});
watch([d.canEdit, d.dirty], ([canEdit, dirty]) => {
  if (canEdit && dirty) scheduleSettingsAutoSave();
  else if (!dirty) cancelSettingsAutoSave();
});
const prefersDark = ref(import.meta.client ? matchMedia("(prefers-color-scheme: dark)").matches : true);
let media: MediaQueryList | undefined,
  stream: EventSource | undefined,
  timer: ReturnType<typeof setInterval> | undefined,
  retry: ReturnType<typeof setTimeout> | undefined,
  stopped = false,
  connecting = false;
let lastEvent = 0;
const updateMedia = () => {
  prefersDark.value = media?.matches ?? true;
};
const dark = computed(
  () =>
    d.settings.value.theme === "dark" ||
    (d.settings.value.theme === "system" && prefersDark.value),
);
const themeVars = computed(() => {
  const s = d.settings.value;
  const accent = validHex(s.accent) ? s.accent : "#FF8A00";
  const rgb = [1, 3, 5].map((offset) => parseInt(accent.slice(offset, offset + 2), 16)).join(",");
  const glow = clamp(s.glow, 0, 1);
  return {
    "--accent": accent,
    "--accent-rgb": rgb,
    "--logo-tint": accentLogoFilter(accent),
    "--glow-top": glow * 0.08,
    "--glow-side": glow * 0.04,
    "--on-accent": onAccent(accent),
    "--opacity": clamp(s.opacity, 0.55, 1),
    "--blur": `${clamp(s.blur, 0, 32)}px`,
    "--glow": glow,
  };
});
// Synchronize the browser canvas, including the pre-Vue loading screen.
watch(dark, (isDark) => {
  if (import.meta.client) {
    document.documentElement.dataset.m4StartupTheme = isDark ? "dark" : "light";
    const nativeWindow = window as Window & { ipc?: { postMessage(message: string): void } };
    nativeWindow.ipc?.postMessage(isDark ? "theme:dark" : "theme:light");
  }
}, { immediate: true, flush: "sync" });
watch(() => themeVars.value["--accent"], (accent) => {
  if (import.meta.client) document.documentElement.style.setProperty("--m4-scroll-accent", accent);
}, { immediate: true, flush: "sync" });
function focusMain() {
  document.getElementById("m4-main")?.focus();
}
function toggleTheme() {
  d.settings.value.theme = dark.value ? "light" : "dark";
}
function cycleAccent() {
  const index = presets.findIndex((p) => p.hex.toUpperCase() === d.settings.value.accent.toUpperCase());
  d.settings.value.accent = presets[(index + 1) % presets.length]!.hex;
}
const links = [
  { to: "/", label: "Датчики", short: "", icon: "activity" },
  { to: "/layout", label: "Расположение", short: "Макет", icon: "layout" },
  { to: "/names", label: "Названия", short: "Имена", icon: "settings" },
  { to: "/llm", label: "LLM", short: "", icon: "brain" },
  { to: "/settings", label: "Общие", short: "", icon: "settings" },
];
function schedule() {
  if (stopped || d.demo.value || retry) return;
  retry = setTimeout(() => {
    retry = undefined;
    void connect();
  }, 3000);
}
function disconnect(message: string) {
  stream?.close();
  stream = undefined;
  d.connection.value = "offline";
  d.error.value = message;
  schedule();
}
async function connect() {
  if (stopped || connecting) return;
  connecting = true;
  try {
    await d.load();
    if (stopped) return;
    stream?.close();
    stream = new EventSource("/api/v1/events");
    lastEvent = Date.now();
    stream.onopen = () => {
      lastEvent = Date.now();
    };
    stream.onmessage = (event) => {
      try {
        d.receive(JSON.parse(event.data));
        lastEvent = Date.now();
        d.connection.value = "live";
      } catch {
        disconnect("Некорректный поток метрик");
      }
    };
    stream.onerror = () =>
      disconnect("Поток метрик отключён. Повторное подключение…");
  } catch (e) {
    if (!stopped) disconnect(e instanceof Error ? e.message : String(e));
  } finally {
    connecting = false;
  }
}
onMounted(() => {
  removeSounds = sounds.install();
  media = matchMedia("(prefers-color-scheme: dark)");
  updateMedia();
  media.addEventListener("change", updateMedia);
  d.demo.value = hostedDemo || route.query.demo === "1";
  if (d.demo.value) {
    d.status.value = demoStatus;
    const appearance = readBrowserAppearance(true);
    d.settings.value = { ...demoSettings(), ...(appearance ?? {}) };
    d.saved.value = { ...demoSettings(), ...(appearance ?? {}) };
    d.ready.value = true;
    d.connection.value = "demo";
    let t = 0;
    for (let i = 0; i < 32; i++) {
      const s = demoSnapshot(i);
      s.timestamp_ms = Date.now() - (32 - i) * 1000;
      d.receive(s);
    }
    timer = setInterval(() => {
      if (!document.hidden) d.receive(demoSnapshot(++t + 32));
    }, 1000);
  } else {
    void connect();
    timer = setInterval(() => {
      if (stream && Date.now() - lastEvent > 15000)
        disconnect("Нет свежих метрик. Повторное подключение…");
    }, 5000);
  }
});
// Persist appearance locally for the preview; live mode follows the last auto-saved agent settings.
watch(
  () => [d.ready.value, d.demo.value, d.settings.value.accent, d.settings.value.theme, d.saved.value.accent, d.saved.value.theme] as const,
  () => {
    if (!d.ready.value) return;
    const source = d.demo.value ? d.settings.value : d.saved.value;
    writeBrowserAppearance(d.demo.value, { accent: source.accent, theme: source.theme });
  },
  { flush: "post" },
);
onBeforeUnmount(() => {
  removeSounds?.();
  document.documentElement.style.removeProperty("--m4-scroll-accent");
  cancelSettingsAutoSave();
  stopped = true;
  media?.removeEventListener("change", updateMedia);
  stream?.close();
  clearInterval(timer);
  clearTimeout(retry);
});
</script>
<template>
  <div
    class="shell"
    :data-connection="d.connection.value"
    :data-theme="dark ? 'dark' : 'light'"
    :style="themeVars"
  >
    <AmbientBackdrop />
    <a class="m4-skip-link" href="#m4-main" @click.prevent="focusMain">Перейти к содержимому</a>
    <header class="header glass liquid-header">
      <div class="brand">
        <img :src="'/logo.png'" alt="M4Dash" width="52" height="52" />
        <div>
          <strong>M4<span>Dash</span></strong
          ><small>SYSTEM MONITOR</small>
        </div>
      </div>
      <nav class="desktop-nav" aria-label="Основная навигация">
        <NuxtLink
          v-for="link in links"
          :key="link.to"
          :to="{ path: link.to, query: d.demo.value ? { demo: '1' } : {} }"
          :class="{ active: route.path === link.to }"
          :aria-current="route.path === link.to ? 'page' : undefined"
          :aria-label="link.label"
          :title="link.label"
          ><DashIcon :name="link.icon" /><span class="nav-label" :class="{ 'has-short': link.short }">{{ link.label }}</span><span v-if="link.short" class="nav-short">{{ link.short }}</span></NuxtLink
        >
      </nav>
      <div class="header-tools">
        <button type="button" class="header-action" data-sound="theme" :disabled="!d.canEdit.value" :aria-label="dark ? 'Светлая тема' : 'Тёмная тема'" :title="dark ? 'Светлая тема' : 'Тёмная тема'" @click="toggleTheme"><HeaderMorphIcon kind="theme" :active="dark" /><span class="header-action-label" aria-hidden="true">Тема</span></button>
        <button type="button" class="header-action accent-action" data-sound="accent" :disabled="!d.canEdit.value" aria-label="Сменить акцент" title="Сменить акцент" @click="cycleAccent"><HeaderMorphIcon kind="accent" :accent="d.settings.value.accent" /><span class="header-action-label" aria-hidden="true">Цвет</span></button>
        <button type="button" class="header-action" data-sound="none" :aria-pressed="sounds.enabled.value" :aria-label="sounds.enabled.value ? 'Выключить звук' : 'Включить звук'" :title="sounds.enabled.value ? 'Выключить звук' : 'Включить звук'" @click="sounds.setEnabled(!sounds.enabled.value)"><HeaderMorphIcon kind="sound" :active="sounds.enabled.value" /><span class="header-action-label" aria-hidden="true">Звук</span></button>
      </div>
      <div class="head-status">
        <span class="state" :class="d.connection.value"
          ><i />{{
            {
              connecting: "Подключение",
              live: "Online",
              offline: "Offline",
              demo: "DEMO",
            }[d.connection.value]
          }}</span
        ><small
          >{{ d.status.value?.platform ?? "Локальный агент" }} ·
          {{ d.status.value?.version ?? "—" }}</small
        >
      </div>
    </header>
    <nav class="bottom-tabbar glass" aria-label="Основная навигация">
      <NuxtLink
        v-for="link in links"
        :key="link.to"
        :to="{ path: link.to, query: d.demo.value ? { demo: '1' } : {} }"
        :class="{ active: route.path === link.to }"
        :aria-current="route.path === link.to ? 'page' : undefined"
        :aria-label="link.label"
        :title="link.label"
        ><DashIcon :name="link.icon" /><span class="nav-label" :class="{ 'has-short': link.short }">{{ link.label }}</span><span v-if="link.short" class="nav-short">{{ link.short }}</span></NuxtLink
      >
    </nav>
    <main id="m4-main" tabindex="-1" class="content tw:mt-[30px]">
      <div v-if="d.demo.value" class="banner demo-banner tw:flex tw:gap-[10px] tw:items-center tw:py-[12px] tw:px-[16px] tw:mb-[16px] tw:rounded-[12px] tw:text-[13px] tw:[overflow-wrap:anywhere]">
        <DashIcon name="info" /><span>Демо · синтетические данные, изменения не затрагивают систему.</span>
        <a v-if="!hostedDemo" :href="baseURL">Выйти из демо</a>
      </div>
      <div v-else-if="d.connection.value !== 'live'" class="banner warning tw:flex tw:gap-[10px] tw:items-center tw:py-[12px] tw:px-[16px] tw:mb-[16px] tw:rounded-[12px] tw:text-[13px] tw:[overflow-wrap:anywhere]">
        <DashIcon name="info" /><span
          >{{
            d.connection.value === "connecting"
              ? "Подключение к локальному M4Dash…"
              : "Агент недоступен. Последние данные, если есть, устарели."
          }}
          {{ d.error.value }}</span
        ><a :href="`${baseURL}?demo=1`">Открыть демо</a>
      </div>
      <NuxtPage />
    </main>
    <CPush />
    <footer class="footer tw:flex tw:justify-between tw:gap-[12px] tw:text-[color:var(--muted)] tw:text-[10px] tw:tracking-[1px] tw:[margin:25px_0_10px]">
      <span>M4Design system <b>by Aleksandr Maltsev</b></span
      ><span
        ><i class="footer-dot" />
        {{ d.status.value?.hostname ?? "LOCALHOST" }} ·
        {{
          d.snapshot.value.timestamp_ms
            ? new Date(d.snapshot.value.timestamp_ms).toLocaleTimeString(
                "ru-RU",
              )
            : "Нет данных"
        }}</span
      >
    </footer>
  </div>
</template>
