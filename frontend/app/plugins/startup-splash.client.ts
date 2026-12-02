// The HTML splash already renders before the JS bundle. Give its first stroke
// pass a short, bounded opportunity to finish on fast boots, never on navigation.
export default defineNuxtPlugin((nuxtApp) => {
  nuxtApp.hook('app:beforeMount', async () => {
    if (document.hidden || window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    const loader = document.getElementById('m4-startup');
    const path = loader?.querySelector('.m4-startup-draw');
    if (!path || typeof path.getAnimations !== 'function') return;
    const animations = path.getAnimations();
    const elapsed = animations[0]?.currentTime;
    if (typeof elapsed !== 'number' || !Number.isFinite(elapsed)) return;
    const remaining = Math.min(1000, Math.max(0, 1350 - elapsed));
    if (remaining > 0) await new Promise<void>(resolve => setTimeout(resolve, remaining));
  });
});
