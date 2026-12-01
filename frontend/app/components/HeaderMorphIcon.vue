<script setup lang="ts">
/* SVG paths, easing and keyframes adapted from M4Proxy SiteHeader.vue.
 * Keep both icon states mounted for continuous transitions; no icon-library swap.
 */
const props = defineProps<{
  kind: "theme" | "accent" | "sound";
  active?: boolean;
  accent?: string;
}>();
const changing = ref(false);
const mounted = ref(false);
let timer: ReturnType<typeof setTimeout> | undefined;
let revision = 0;
const durations = { theme: 980, accent: 500, sound: 620 };
onMounted(() => { mounted.value = true; });
watch(() => props.kind === "accent" ? props.accent : props.active, async () => {
  if (!mounted.value) return;
  const token = ++revision;
  clearTimeout(timer);
  changing.value = false;
  await nextTick();
  if (!mounted.value || token !== revision) return;
  // Flush the previous animation state even for rapid repeated clicks.
  await new Promise<void>(resolve => requestAnimationFrame(() => resolve()));
  if (!mounted.value || token !== revision) return;
  changing.value = true;
  timer = setTimeout(() => { changing.value = false; }, durations[props.kind]);
});
onBeforeUnmount(() => {
  mounted.value = false;
  revision++;
  clearTimeout(timer);
});
</script>
<template>
<span v-if="kind === 'theme'"
            class="theme-morph-icon"
            :class="[
              active ? 'theme-morph-icon--sun' : 'theme-morph-icon--moon',
              changing ? 'theme-morph-icon--is-changing' : ''
            ]"
            aria-hidden="true"
          >
            <!-- Sun -->
            <svg class="theme-morph-svg theme-morph-sun" viewBox="0 0 24 24" fill="none">
              <g class="theme-sun-rays">
                <path d="M12 3v2.2" />
                <path d="M12 18.8V21" />
                <path d="M4.2 12H2" />
                <path d="M22 12h-2.2" />
                <path d="M5.4 5.4 4 4" />
                <path d="M20 20l-1.4-1.4" />
                <path d="M18.6 5.4 20 4" />
                <path d="M4 20l1.4-1.4" />
              </g>
              <circle class="theme-sun-core" cx="12" cy="12" r="4.2" />
            </svg>

            <!-- Moon -->
            <svg class="theme-morph-svg theme-morph-moon" viewBox="0 0 24 24" fill="none">
              <path
                class="theme-moon-path"
                d="M20 14.5A8.5 8.5 0 1 1 9.5 4a7 7 0 1 0 10.5 10.5Z"
              />
            </svg>
          </span>
<span v-else-if="kind === 'accent'"
            class="accent-vibe-icon"
            :class="changing ? 'accent-vibe-icon--active' : ''"
            aria-hidden="true"
          >
            <svg
              class="accent-vibe-svg h-[22px] w-[22px] shrink-0 text-[var(--accent)] transition-transform duration-300 group-hover:rotate-12 group-hover:scale-110 sm:h-5 sm:w-5"
              viewBox="0 0 24 24"
              fill="none"
            >
              <path class="accent-palette-body" d="M12 3a9 9 0 1 0 0 18 2.7 2.7 0 0 0 2.7-2.7V17a2 2 0 0 1 2-2h1.3a2.7 2.7 0 0 0 0-5.4H17a2 2 0 0 1-2-2V5.7A2.7 2.7 0 0 0 12 3Z" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" />
              <circle class="accent-palette-dot accent-palette-dot--one" cx="8.2" cy="9" r="1.05" fill="currentColor" />
              <circle class="accent-palette-dot accent-palette-dot--two" cx="6.8" cy="13.4" r="1.05" fill="currentColor" />
              <circle class="accent-palette-dot accent-palette-dot--three" cx="10.2" cy="15.8" r="1.05" fill="currentColor" />
            </svg>
          </span>
<span v-else
            class="sound-morph-icon"
            :class="[
              active ? 'sound-morph-icon--on' : 'sound-morph-icon--off',
              changing ? 'sound-morph-icon--is-changing' : ''
            ]"
            aria-hidden="true"
          >
            <svg
              class="sound-morph-svg h-[22px] w-[22px] shrink-0 text-[var(--accent)] transition-transform duration-300 group-hover:scale-110 sm:h-5 sm:w-5"
              viewBox="0 0 24 24"
              fill="none"
            >
              <path class="sound-speaker" d="M11 5 6.5 9H4v6h2.5L11 19V5Z" fill="currentColor" />

              <g class="sound-waves">
                <path class="sound-wave sound-wave--inner" d="M14.5 8.5a4.5 4.5 0 0 1 0 7" />
                <path class="sound-wave sound-wave--outer" d="M16.8 6.2a7.5 7.5 0 0 1 0 11.6" />
              </g>

              <g class="sound-cross">
                <path class="sound-cross-line sound-cross-line--one" d="M15.5 9.5 20 14" />
                <path class="sound-cross-line sound-cross-line--two" d="M20 9.5 15.5 14" />
              </g>
            </svg>
          </span>
</template>
<style scoped>
.theme-morph-icon {
  position: relative;
  display: inline-flex;
  width: 22px;
  height: 22px;
  flex: 0 0 auto;
  color: var(--accent);
  transition: transform 0.72s cubic-bezier(0.16, 1, 0.3, 1);
}

.theme-morph-svg {
  position: absolute;
  inset: 0;
  width: 22px;
  height: 22px;
  color: var(--accent);
  transition:
    opacity 0.78s cubic-bezier(0.16, 1, 0.3, 1),
    transform 0.92s cubic-bezier(0.16, 1, 0.3, 1),
    filter 0.92s cubic-bezier(0.16, 1, 0.3, 1);
}

.theme-sun-rays path,
.theme-sun-core,
.theme-moon-path {
  stroke: currentColor;
  stroke-width: 1.8;
  stroke-linecap: round;
  stroke-linejoin: round;
  transition:
    stroke-dashoffset 0.92s cubic-bezier(0.16, 1, 0.3, 1),
    opacity 0.64s ease,
    transform 0.92s cubic-bezier(0.16, 1, 0.3, 1),
    fill-opacity 0.78s ease;
}

.theme-sun-rays path {
  stroke-dasharray: 4;
  stroke-dashoffset: 4;
  transform-origin: 12px 12px;
}

.theme-sun-core {
  fill: transparent;
  stroke-dasharray: 28;
  stroke-dashoffset: 28;
  transform-origin: 12px 12px;
}

.theme-moon-path {
  fill: currentColor;
  fill-opacity: 0;
  stroke-dasharray: 58;
  stroke-dashoffset: 58;
  transform-origin: 12px 12px;
}

.theme-morph-icon--sun .theme-morph-sun {
  opacity: 1;
  transform: rotate(0deg) scale(1);
  filter: blur(0);
}

.theme-morph-icon--sun .theme-sun-rays path,
.theme-morph-icon--sun .theme-sun-core {
  stroke-dashoffset: 0;
  opacity: 1;
}

.theme-morph-icon--sun .theme-morph-moon {
  opacity: 0;
  transform: rotate(-28deg) scale(0.78);
  filter: blur(4px);
}

.theme-morph-icon--sun .theme-moon-path {
  stroke-dashoffset: 58;
  fill-opacity: 0;
  opacity: 0;
}

.theme-morph-icon--moon .theme-morph-sun {
  opacity: 0;
  transform: rotate(28deg) scale(0.78);
  filter: blur(4px);
}

.theme-morph-icon--moon .theme-sun-rays path,
.theme-morph-icon--moon .theme-sun-core {
  stroke-dashoffset: 28;
  opacity: 0;
}

.theme-morph-icon--moon .theme-morph-moon {
  opacity: 1;
  transform: rotate(0deg) scale(1);
  filter: blur(0);
}

.theme-morph-icon--moon .theme-moon-path {
  stroke-dashoffset: 0;
  fill-opacity: 1;
  opacity: 1;
}

@media (hover: hover) and (pointer: fine) {
.header-action:hover .theme-morph-icon {
  transform: scale(1.08);
}
}


.theme-morph-icon--is-changing {
  animation: theme-morph-breathe 0.98s cubic-bezier(0.16, 1, 0.3, 1);
}

.theme-morph-icon--is-changing .theme-morph-svg {
  transition-duration: 0.98s;
}

.theme-morph-icon--sun .theme-sun-rays path:nth-child(1) { transition-delay: 0.04s; }
.theme-morph-icon--sun .theme-sun-rays path:nth-child(2) { transition-delay: 0.07s; }
.theme-morph-icon--sun .theme-sun-rays path:nth-child(3) { transition-delay: 0.10s; }
.theme-morph-icon--sun .theme-sun-rays path:nth-child(4) { transition-delay: 0.13s; }
.theme-morph-icon--sun .theme-sun-rays path:nth-child(5) { transition-delay: 0.16s; }
.theme-morph-icon--sun .theme-sun-rays path:nth-child(6) { transition-delay: 0.19s; }
.theme-morph-icon--sun .theme-sun-rays path:nth-child(7) { transition-delay: 0.22s; }
.theme-morph-icon--sun .theme-sun-rays path:nth-child(8) { transition-delay: 0.25s; }
.theme-morph-icon--sun .theme-sun-core { transition-delay: 0.08s; }

.theme-morph-icon--moon .theme-moon-path { transition-delay: 0.08s; }


.accent-vibe-icon,
.sound-morph-icon {
  position: relative;
  display: inline-flex;
  width: 22px;
  height: 22px;
  flex: 0 0 auto;
  color: var(--accent);
  transform-origin: 50% 50%;
}

.accent-vibe-svg,
.sound-morph-svg {
  width: 22px;
  height: 22px;
  color: var(--accent);
  transform-origin: 50% 50%;
}

.accent-palette-body {
  stroke-dasharray: 68;
  stroke-dashoffset: 0;
  transform-origin: 12px 12px;
  transition:
    stroke-dashoffset 0.5s cubic-bezier(0.18, 1, 0.32, 1),
    filter 0.5s cubic-bezier(0.18, 1, 0.32, 1);
}

.accent-palette-dot {
  transform-origin: center;
  transition:
    transform 0.5s cubic-bezier(0.18, 1, 0.32, 1),
    opacity 0.32s ease;
}

.accent-vibe-icon--active {
  animation: accent-liquid-vibrate 0.5s cubic-bezier(0.18, 1, 0.32, 1);
}

.accent-vibe-icon--active .accent-vibe-svg {
  animation: accent-liquid-svg-wobble 0.5s cubic-bezier(0.18, 1, 0.32, 1);
}

.accent-vibe-icon--active .accent-palette-body {
  animation: accent-palette-redraw 0.5s cubic-bezier(0.18, 1, 0.32, 1);
  filter: drop-shadow(0 0 10px color-mix(in srgb, var(--accent) 50%, transparent));
}

.accent-vibe-icon--active .accent-palette-dot--one {
  animation: accent-dot-pop-one 0.5s cubic-bezier(0.18, 1, 0.32, 1);
}

.accent-vibe-icon--active .accent-palette-dot--two {
  animation: accent-dot-pop-two 0.5s cubic-bezier(0.18, 1, 0.32, 1);
}

.accent-vibe-icon--active .accent-palette-dot--three {
  animation: accent-dot-pop-three 0.5s cubic-bezier(0.18, 1, 0.32, 1);
}

.sound-morph-icon {
  transition: transform 0.62s cubic-bezier(0.16, 1, 0.3, 1);
}

.sound-speaker {
  transform-origin: 8px 12px;
  transition:
    transform 0.62s cubic-bezier(0.16, 1, 0.3, 1),
    opacity 0.42s ease,
    filter 0.62s cubic-bezier(0.16, 1, 0.3, 1);
}

.sound-wave,
.sound-cross-line {
  fill: none;
  stroke: currentColor;
  stroke-width: 1.8;
  stroke-linecap: round;
  stroke-linejoin: round;
  transform-origin: 17px 12px;
  transition:
    stroke-dashoffset 0.62s cubic-bezier(0.16, 1, 0.3, 1),
    opacity 0.42s ease,
    transform 0.62s cubic-bezier(0.16, 1, 0.3, 1),
    filter 0.62s cubic-bezier(0.16, 1, 0.3, 1);
}

.sound-wave--inner {
  stroke-dasharray: 16;
  stroke-dashoffset: 16;
}

.sound-wave--outer {
  stroke-dasharray: 24;
  stroke-dashoffset: 24;
  opacity: 0.8;
}

.sound-cross-line {
  stroke-dasharray: 8;
  stroke-dashoffset: 8;
  opacity: 0;
}

.sound-morph-icon--on .sound-speaker {
  transform: scale(1) translateX(0);
  opacity: 1;
  filter: blur(0);
}

.sound-morph-icon--on .sound-wave {
  stroke-dashoffset: 0;
  opacity: 1;
  transform: translateX(0) scale(1);
  filter: blur(0);
}

.sound-morph-icon--on .sound-wave--outer {
  opacity: 0.8;
}

.sound-morph-icon--on .sound-cross-line {
  stroke-dashoffset: 8;
  opacity: 0;
  transform: rotate(-24deg) scale(0.72);
  filter: blur(3px);
}

.sound-morph-icon--off .sound-speaker {
  transform: scale(0.96) translateX(-0.5px);
  opacity: 0.92;
}

.sound-morph-icon--off .sound-wave {
  stroke-dashoffset: 24;
  opacity: 0;
  transform: translateX(-2px) scale(0.72);
  filter: blur(3px);
}

.sound-morph-icon--off .sound-cross-line {
  stroke-dashoffset: 0;
  opacity: 1;
  transform: rotate(0deg) scale(1);
  filter: blur(0);
}

.sound-morph-icon--is-changing {
  animation: sound-morph-pulse 0.62s cubic-bezier(0.16, 1, 0.3, 1);
}

.sound-morph-icon--is-changing .sound-speaker {
  animation: sound-speaker-liquid 0.62s cubic-bezier(0.16, 1, 0.3, 1);
}

.sound-morph-icon--on .sound-wave--inner { transition-delay: 0.08s; }
.sound-morph-icon--on .sound-wave--outer { transition-delay: 0.16s; }
.sound-morph-icon--off .sound-cross-line--one { transition-delay: 0.08s; }
.sound-morph-icon--off .sound-cross-line--two { transition-delay: 0.16s; }

@keyframes theme-morph-breathe {
  0% { transform: scale(0.96) rotate(-3deg); }
  48% { transform: scale(1.11) rotate(2deg); }
  100% { transform: scale(1) rotate(0deg); }
}

@keyframes accent-liquid-vibrate {
  0% { transform: scale(1) rotate(0deg) skewX(0deg); }
  12% { transform: scale(1.16, 0.86) rotate(-9deg) skewX(-8deg); }
  24% { transform: scale(0.9, 1.14) rotate(8deg) skewX(7deg); }
  38% { transform: scale(1.1, 0.92) rotate(-6deg) skewX(-5deg); }
  56% { transform: scale(0.96, 1.06) rotate(4deg) skewX(3deg); }
  74% { transform: scale(1.04, 0.98) rotate(-2deg) skewX(-2deg); }
  100% { transform: scale(1) rotate(0deg) skewX(0deg); }
}

@keyframes accent-liquid-svg-wobble {
  0% { filter: blur(0); }
  22% { filter: blur(0.7px); }
  56% { filter: blur(0.35px); }
  100% { filter: blur(0); }
}

@keyframes accent-palette-redraw {
  0% { stroke-dashoffset: 0; }
  18% { stroke-dashoffset: 24; }
  100% { stroke-dashoffset: 0; }
}

@keyframes accent-dot-pop-one {
  0% { transform: scale(1); opacity: 1; }
  20% { transform: translate(1px, -1px) scale(0.35); opacity: 0.45; }
  58% { transform: translate(-1px, 1px) scale(1.35); opacity: 1; }
  100% { transform: translate(0, 0) scale(1); opacity: 1; }
}

@keyframes accent-dot-pop-two {
  0% { transform: scale(1); opacity: 1; }
  26% { transform: translate(-1px, 1px) scale(0.32); opacity: 0.4; }
  64% { transform: translate(1px, -1px) scale(1.32); opacity: 1; }
  100% { transform: translate(0, 0) scale(1); opacity: 1; }
}

@keyframes accent-dot-pop-three {
  0% { transform: scale(1); opacity: 1; }
  32% { transform: translate(1px, 1px) scale(0.3); opacity: 0.4; }
  70% { transform: translate(-1px, -1px) scale(1.3); opacity: 1; }
  100% { transform: translate(0, 0) scale(1); opacity: 1; }
}

@keyframes sound-morph-pulse {
  0% { transform: scale(0.96) rotate(0deg); }
  36% { transform: scale(1.13) rotate(-4deg); }
  68% { transform: scale(0.98) rotate(2deg); }
  100% { transform: scale(1) rotate(0deg); }
}

@keyframes sound-speaker-liquid {
  0% { filter: blur(0); }
  32% { filter: blur(0.65px) drop-shadow(0 0 8px color-mix(in srgb, var(--accent) 38%, transparent)); }
  100% { filter: blur(0); }
}
/* Preserve fixed hit targets and the source icon animation on touch devices. */
.theme-morph-icon,.accent-vibe-icon,.sound-morph-icon{pointer-events:none}
.theme-morph-svg,.accent-vibe-svg,.sound-morph-svg{display:block;width:22px;height:22px}
.accent-palette-dot{transform-box:fill-box}
@media(prefers-reduced-motion:reduce){
 .theme-morph-icon,.theme-morph-icon *,.accent-vibe-icon,.accent-vibe-icon *,.sound-morph-icon,.sound-morph-icon *{animation:none!important;transition:none!important;transition-delay:0s!important}
}

</style>
