<script setup lang="ts">
const base = useRuntimeConfig().app.baseURL.replace(/\/?$/, "/");
const ribbon = base + "art/ribbon.svg";
</script>

<template>
  <!-- Retain ambient-ribbon as the existing GSAP startup target. No scroll listeners. -->
  <div class="ambient-ribbon m4-atmosphere tw:fixed tw:inset-0 tw:pointer-events-none tw:overflow-hidden" aria-hidden="true">
    <div class="atmos-halo tw:absolute tw:inset-0" />
    <div class="atmos-sphere sphere-north" />
    <div class="atmos-sphere sphere-west" />
    <div class="atmos-sphere sphere-east" />
    <div class="atmos-sphere sphere-south" />

    <img class="atmos-original" :src="ribbon" alt="" draggable="false" decoding="async" />

    <svg class="atmos-waves tw:absolute tw:inset-0 tw:w-full tw:h-full" viewBox="0 0 1440 960" preserveAspectRatio="xMidYMid slice" fill="none" focusable="false">
      <defs>
        <linearGradient id="m4-atmos-west-line" x1="0" y1="1" x2="1" y2="0">
          <stop stop-color="currentColor" stop-opacity="0" />
          <stop offset=".24" stop-color="currentColor" stop-opacity=".45" />
          <stop offset=".48" stop-color="currentColor" stop-opacity=".86" />
          <stop offset=".58" stop-color="var(--atmos-silver)" stop-opacity=".68" />
          <stop offset=".74" stop-color="currentColor" stop-opacity=".32" />
          <stop offset="1" stop-color="currentColor" stop-opacity="0" />
        </linearGradient>
        <linearGradient id="m4-atmos-east-line" x1="1" y1="1" x2="0" y2="0">
          <stop stop-color="currentColor" stop-opacity="0" />
          <stop offset=".32" stop-color="currentColor" stop-opacity=".56" />
          <stop offset=".52" stop-color="var(--atmos-silver)" stop-opacity=".73" />
          <stop offset=".71" stop-color="currentColor" stop-opacity=".30" />
          <stop offset="1" stop-color="currentColor" stop-opacity="0" />
        </linearGradient>
        <linearGradient id="m4-atmos-west-fill" x1="0" y1="1" x2=".8" y2="0">
          <stop stop-color="currentColor" stop-opacity="0" />
          <stop offset=".52" stop-color="currentColor" stop-opacity=".12" />
          <stop offset=".78" stop-color="var(--atmos-silver)" stop-opacity=".045" />
          <stop offset="1" stop-color="currentColor" stop-opacity="0" />
        </linearGradient>
        <linearGradient id="m4-atmos-east-fill" x1="1" y1="0" x2="0" y2="1">
          <stop stop-color="currentColor" stop-opacity="0" />
          <stop offset=".46" stop-color="currentColor" stop-opacity=".095" />
          <stop offset="1" stop-color="currentColor" stop-opacity="0" />
        </linearGradient>
        <radialGradient id="m4-atmos-ring" cx=".36" cy=".2" r=".82">
          <stop stop-color="var(--atmos-silver)" stop-opacity=".38" />
          <stop offset=".7" stop-color="currentColor" stop-opacity=".16" />
          <stop offset="1" stop-color="currentColor" stop-opacity="0" />
        </radialGradient>
      </defs>

      <!-- Sculptural silk folds: broad translucent volumes, narrow optical rims. -->
      <g>
        <path d="M-150 560C72 713 182 795 370 714S640 440 839 512 1130 807 1530 656L1530 708C1150 850 1042 655 827 560S560 715 385 772 73 759-150 614Z" fill="url(#m4-atmos-west-fill)" />
        <path d="M-150 560C72 713 182 795 370 714S640 440 839 512 1130 807 1530 656" stroke="url(#m4-atmos-west-line)" stroke-width="20" opacity=".075" />
        <path d="M-150 560C72 713 182 795 370 714S640 440 839 512 1130 807 1530 656" stroke="url(#m4-atmos-west-line)" stroke-width="5" opacity=".17" />
        <path d="M-150 560C72 713 182 795 370 714S640 440 839 512 1130 807 1530 656" stroke="url(#m4-atmos-west-line)" stroke-width="1.35" />
        <path d="M-150 581C80 746 198 813 381 738S650 465 836 535 1137 823 1530 675" stroke="url(#m4-atmos-west-line)" stroke-width=".85" opacity=".58" />
        <path d="M-150 614C73 759 210 835 385 772S612 462 827 560 1150 850 1530 708" stroke="url(#m4-atmos-west-line)" stroke-width=".7" opacity=".30" />
      </g>
      <g>
        <path d="M1610 183C1340 238 1170 308 1205 461S1478 699 1222 844 821 880 692 1020L788 1040C960 909 1150 987 1301 866S1515 682 1265 457 1452 271 1610 240Z" fill="url(#m4-atmos-east-fill)" />
        <path d="M1610 183C1340 238 1170 308 1205 461S1478 699 1222 844 821 880 692 1020" stroke="url(#m4-atmos-east-line)" stroke-width="12" opacity=".08" />
        <path d="M1610 183C1340 238 1170 308 1205 461S1478 699 1222 844 821 880 692 1020" stroke="url(#m4-atmos-east-line)" stroke-width="1.2" />
        <path d="M1610 215C1380 257 1205 328 1234 465S1500 706 1267 851 869 912 745 1030" stroke="url(#m4-atmos-east-line)" stroke-width=".8" opacity=".54" />
        <path d="M-120 111C162 21 288 162 475 146S804-31 1031 58 1303 127 1540-35" stroke="url(#m4-atmos-west-line)" stroke-width=".85" opacity=".44" />
      </g>
      <!-- Fine orbital contours echo the spherical light volumes. -->
      <ellipse cx="120" cy="760" rx="256" ry="246" transform="rotate(-24 120 760)" stroke="url(#m4-atmos-ring)" stroke-width="1" opacity=".38" />
      <ellipse cx="1350" cy="317" rx="238" ry="230" transform="rotate(18 1350 317)" stroke="url(#m4-atmos-ring)" stroke-width=".9" opacity=".29" />
    </svg>
    <div class="atmos-vignette tw:absolute tw:inset-0" />
  </div>
</template>

<style scoped>
.m4-atmosphere {
  /* Explicit fallback as well as utilities: viewport stays fixed under the
     shell's isolated stacking context, never under a transformed card. */
  position: fixed;
  inset: 0;
  z-index: -1;
  overflow: hidden;
  pointer-events: none;
  user-select: none;
  color: var(--accent);
}
.atmos-halo {
  background:
    radial-gradient(ellipse 54% 43% at 2% 0%,rgba(var(--accent-rgb),.63),transparent 75%),
    radial-gradient(ellipse 49% 47% at 100% 33%,rgba(var(--accent-rgb),.48),transparent 80%),
    radial-gradient(ellipse 48% 50% at 10% 100%,rgba(var(--accent-rgb),.55),transparent 77%),
    radial-gradient(ellipse 52% 30% at 62% 110%,var(--atmos-neutral),transparent 80%);
  opacity: var(--atmos-ambient);
}
.atmos-sphere {
  position: absolute;
  aspect-ratio: 1;
  border-radius: 50%;
  opacity: var(--atmos-sphere);
  background:
    radial-gradient(circle at 31% 21%,rgba(255,255,255,.23),transparent 23%),
    radial-gradient(circle at 33% 30%,color-mix(in srgb,var(--accent) 68%,var(--atmos-silver)),color-mix(in srgb,var(--accent) 25%,var(--atmos-depth)) 36%,var(--atmos-depth) 68%,transparent 73%);
  -webkit-mask-image: radial-gradient(circle,#000 28%,#000b 52%,transparent 73%);
  mask-image: radial-gradient(circle,#000 28%,#000b 52%,transparent 73%);
}
.sphere-north { width: clamp(320px,46vw,920px); right: -19%; top: -43%; }
.sphere-west { width: clamp(420px,56vw,1080px); left: -27%; bottom: -44%; }
.sphere-east { width: clamp(280px,32vw,640px); right: -19%; top: 34%; opacity: calc(var(--atmos-sphere) * .68); }
.sphere-south { width: clamp(230px,30vw,620px); right: 11%; bottom: -43%; opacity: calc(var(--atmos-sphere) * .48); }
.atmos-original {
  position: absolute;
  top: -2%;
  left: -4%;
  width: 108%;
  height: clamp(210px,42vh,520px);
  object-fit: fill;
  filter: var(--logo-tint,hue-rotate(0deg));
  opacity: var(--atmos-ribbon);
  -webkit-mask-image: linear-gradient(#000 0%,#000 66%,transparent);
  mask-image: linear-gradient(#000 0%,#000 66%,transparent);
}
.atmos-waves { color: var(--accent); opacity: var(--atmos-wave); }
.atmos-vignette {
  background: radial-gradient(ellipse 72% 75% at 50% 45%,transparent 58%,rgba(0,0,0,.08));
}
:global(.shell[data-theme="light"]) .atmos-vignette { opacity: 0; }
@media (max-width: 720px), (max-width: 1000px) and (pointer: coarse) {
  .atmos-original { top: 0; left: -42%; width: 185%; height: 32vh; }
  .sphere-north { right: -50%; top: -26%; }
  .sphere-west { left: -64%; bottom: -22%; }
  .sphere-east { right: -53%; }
  .sphere-south { display: none; }
  .atmos-waves { opacity: calc(var(--atmos-wave) * .8); }
}
@media (prefers-reduced-transparency: reduce), (forced-colors: active), print {
  .m4-atmosphere { display: none !important; }
}
</style>
