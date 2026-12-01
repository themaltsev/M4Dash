// UI-only preferences; never persisted to the Rust settings contract.
const samples = {
  tap: ["click-1.mp3", .30, .96],
  toggle: ["click-2.mp3", .30, .96],
  success: ["nfcsuccess-np.mp3", .55, 1],
  error: ["nfc-failure-np.mp3", .55, 1],
  theme: ["low-battery-np.mp3", .34, 1],
  accent: ["charging-np.mp3", .32, 1],
  tick: ["digital-crown-tick.mp3", .42, 1.12],
  enabled: ["trusted-np.mp3", .34, 1],
} as const;
export type UISound = keyof typeof samples;
const key = "m4dash-ui-sound-v1";
const elements = new Map<UISound, HTMLAudioElement>();
const buffers = new Map<UISound, AudioBuffer>();
let context: AudioContext | undefined;
let warmup: Promise<void> | undefined;
let active: AudioBufferSourceNode | undefined;
let playing: HTMLAudioElement | undefined;
let tickAt = -Infinity;
let lastAt = -Infinity;
let lastKind: UISound | undefined;
let base = "/";
function url(name: string) { return base.replace(/\/?$/, "/") + "sounds/" + name; }
function element(kind: UISound) {
  let audio = elements.get(kind);
  if (!audio) {
    audio = new Audio(url(samples[kind][0]));
    audio.preload = "auto";
    elements.set(kind, audio);
  }
  return audio;
}
function stop() {
  try { active?.stop(); } catch {}
  active = undefined;
  playing?.pause();
  playing = undefined;
}
function unlock() {
  try {
    const Ctor = window.AudioContext ?? (window as Window & { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
    if (!Ctor) return;
    context ??= new Ctor({ latencyHint: "interactive" });
    if (context.state !== "running") void context.resume().catch(() => {});
    if (!warmup) {
      const ctx = context;
      warmup = Promise.allSettled((Object.keys(samples) as UISound[]).map(async (kind) => {
        const r = await fetch(url(samples[kind][0]), { cache: "force-cache" });
        if (r.ok) buffers.set(kind, await ctx.decodeAudioData(await r.arrayBuffer()));
      })).then(() => {});
    }
  } catch { /* HTML audio fallback */ }
}
export function useUiSounds() {
  const enabled = useState("m4dash-sounds-enabled", () => true);
  const volume = useState("m4dash-sounds-volume", () => .5);
  const config = useRuntimeConfig();
  function persist() {
    try { localStorage.setItem(key, JSON.stringify({ enabled: enabled.value, volume: volume.value })); } catch {}
  }
  function load() {
    if (!import.meta.client) return;
    base = config.app.baseURL;
    try {
      const value = JSON.parse(localStorage.getItem(key) ?? "null");
      if (typeof value?.enabled === "boolean") enabled.value = value.enabled;
      if (typeof value?.volume === "number" && Number.isFinite(value.volume)) volume.value = Math.max(0, Math.min(1, value.volume));
    } catch {}
  }
  function play(kind: UISound = "tap", force = false) {
    if (!import.meta.client || (!enabled.value && !force) || volume.value <= 0) return;
    const now = performance.now();
    if (kind === "tick" && now - tickAt < 90) return;
    if (lastKind === kind && now - lastAt < 55) return;
    if (kind === "tick") tickAt = now;
    lastAt = now; lastKind = kind;
    const [, level, rate] = samples[kind];
    stop();
    try {
      const buffer = buffers.get(kind);
      if (context?.state === "running" && buffer) {
        const source = context.createBufferSource();
        const gain = context.createGain();
        source.buffer = buffer;
        source.playbackRate.value = rate;
        gain.gain.value = level * volume.value;
        source.connect(gain); gain.connect(context.destination);
        source.onended = () => { source.disconnect(); gain.disconnect(); if (active === source) active = undefined; };
        active = source;
        source.start();
        return;
      }
      const audio = element(kind);
      audio.currentTime = 0;
      audio.volume = level * volume.value;
      audio.playbackRate = rate;
      playing = audio;
      void audio.play().catch(() => {});
    } catch { /* audio must never break UI */ }
  }
  function setEnabled(value: boolean) {
    if (!import.meta.client || enabled.value === value) return;
    enabled.value = value; persist();
    if (value) { unlock(); play("enabled"); } else { stop(); }
  }
  function setVolume(value: number) {
    if (!Number.isFinite(value)) return;
    volume.value = Math.max(0, Math.min(1, value)); persist();
    if (!volume.value) stop();
  }
  function install() {
    load();
    if (!import.meta.client) return () => {};
    const onGesture = (e: Event) => { if (e.isTrusted && enabled.value) unlock(); };
    const target = (e: Event) => e.target instanceof Element ? e.target : null;
    function ignored(el: Element) { return !!el.closest('[data-sound="none"],[disabled],[aria-disabled="true"],fieldset:disabled'); }
    function click(e: MouseEvent) {
      if (!e.isTrusted) return;
      const el = target(e)?.closest('button,a[href],summary,[role="button"],[role="switch"]');
      if (!el || ignored(el)) return;
      if (el.matches('[aria-current="page"]')) return;
      const explicit = el.getAttribute("data-sound");
      if (explicit && Object.prototype.hasOwnProperty.call(samples, explicit)) { play(explicit as UISound); return; }
      play(el.matches('[role="switch"],.icon-button.danger') ? "toggle" : "tap");
    }
    function change(e: Event) {
      if (!e.isTrusted) return;
      const el = target(e);
      if (!el || ignored(el) || !el.matches("input,select,textarea")) return;
      if (el.matches('input[type="range"]')) return;
      play(el.matches('input[type="color"]') ? "accent" : el.matches('input[type="checkbox"],input[type="radio"]') ? "toggle" : "tap");
    }
    function input(e: Event) {
      if (!e.isTrusted) return;
      const el = target(e);
      if (el && !ignored(el) && el.matches('input[type="range"]')) play("tick");
    }
    document.addEventListener("pointerdown", onGesture, true);
    document.addEventListener("keydown", onGesture, true);
    document.addEventListener("click", click, true);
    document.addEventListener("change", change, true);
    document.addEventListener("input", input, true);
    return () => {
      document.removeEventListener("pointerdown", onGesture, true);
      document.removeEventListener("keydown", onGesture, true);
      document.removeEventListener("click", click, true);
      document.removeEventListener("change", change, true);
      document.removeEventListener("input", input, true);
      stop();
    };
  }
  return { enabled, volume, play, setEnabled, setVolume, install };
}
