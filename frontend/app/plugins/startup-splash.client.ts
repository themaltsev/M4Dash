import { gsap } from 'gsap'
import { readBrowserAppearance } from '~/utils/appearanceStorage'

// Nuxt owns the splash. Never reparent an opaque loader or its stylesheet.
export default defineNuxtPlugin((nuxtApp) => {
  const demo = useRuntimeConfig().app.baseURL === '/m4dash/' || new URLSearchParams(location.search).get('demo') === '1'
  const cached = readBrowserAppearance(demo)
  if (cached) {
    document.documentElement.style.setProperty('--m4-startup-accent', cached.accent)
    document.documentElement.dataset.m4StartupTheme = cached.theme === 'light' || (cached.theme === 'system' && matchMedia('(prefers-color-scheme: light)').matches) ? 'light' : 'dark'
  }
  const reduced = matchMedia('(prefers-reduced-motion: reduce)')
  let mounted = false
  let finished = false
  let frame = 0
  let timeout: ReturnType<typeof setTimeout> | undefined
  let timeline: ReturnType<typeof gsap.timeline> | undefined
  const originals = new Map<HTMLElement, { opacity: string; transform: string; origin: string }>()

  function removeSplash() {
    if (!mounted) return
    // Only remove stale splash markup, never the app root or its contents.
    document.querySelectorAll('#m4-startup').forEach(el => el.remove())
  }
  function finish() {
    finished = true
    clearTimeout(timeout)
    cancelAnimationFrame(frame)
    try { timeline?.kill() } catch (error) { console.warn('[M4Dash] Intro cleanup:', error) }
    timeline = undefined
    for (const [el, saved] of originals) {
      el.style.opacity = saved.opacity
      el.style.transform = saved.transform
      el.style.transformOrigin = saved.origin
    }
    originals.clear()
    removeSplash()
    window.removeEventListener('m4dash:theme-change', finish)
    window.removeEventListener('pagehide', finish)
    window.removeEventListener('pointerdown', finish, true)
    window.removeEventListener('keydown', finish, true)
    document.removeEventListener('visibilitychange', onVisibility)
    reduced.removeEventListener('change', onReduced)
  }
  function onVisibility() { if (document.hidden) finish() }
  function onReduced() { if (reduced.matches) finish() }
  function enter() {
    if (finished || !mounted || timeline) return
    const main = document.querySelector<HTMLElement>('.shell > main.content')
    if (!main || !main.querySelector('.page-heading,.card')) return
    removeSplash()
    if (reduced.matches || document.hidden || main.closest('.shell')?.getAttribute('data-theme') === 'light') { finish(); return }
    const heading = main.querySelector<HTMLElement>('.page-heading')
    const cards = [...main.querySelectorAll<HTMLElement>('.card')].filter(el => !el.parentElement?.closest('.card'))
    const targets = [...(heading ? [heading] : []), ...cards]
    const compact = matchMedia('(max-width:720px), (max-width:1000px) and (pointer:coarse)').matches
    clearTimeout(timeout)
    timeout = setTimeout(finish, 1500)
    try {
      timeline = gsap.timeline({ paused: true, defaults: { ease: 'power3.out' }, onComplete: () => queueMicrotask(finish) })
      targets.forEach((el, i) => {
        const opacity = Number(getComputedStyle(el).opacity)
        if (!Number.isFinite(opacity) || opacity <= 0) return
        originals.set(el, { opacity: el.style.opacity, transform: el.style.transform, origin: el.style.transformOrigin })
        timeline!.fromTo(el, { opacity: opacity * .65, y: compact ? 8 : 14 }, {
          opacity, y: 0, duration: .45, immediateRender: false,
        }, Math.min(i, 9) * .06)
      })
      timeline.play()
    } catch (error) {
      console.warn('[M4Dash] Intro skipped:', error)
      finish()
    }
  }
  nuxtApp.hook('app:mounted', () => {
    mounted = true
    if (finished) { removeSplash(); return }
    window.addEventListener('m4dash:theme-change', finish)
    window.addEventListener('pagehide', finish)
    window.addEventListener('pointerdown', finish, true)
    window.addEventListener('keydown', finish, true)
    document.addEventListener('visibilitychange', onVisibility)
    reduced.addEventListener('change', onReduced)
    timeout = setTimeout(finish, 1500)
    frame = requestAnimationFrame(enter)
  })
  nuxtApp.hook('page:finish', enter)
  nuxtApp.hook('page:start', () => { if (mounted && timeline) finish() })
  nuxtApp.hook('app:error', finish)
  if (import.meta.hot) import.meta.hot.dispose(finish)
})
