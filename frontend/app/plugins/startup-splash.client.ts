import { gsap } from 'gsap'
import { readBrowserAppearance } from '~/utils/appearanceStorage'

// One timeline per full document load. Nuxt owns its SPA wrapper; we temporarily
// move only our inner splash and its CSS outside that wrapper for the handoff.
export default defineNuxtPlugin((nuxtApp) => {
  // Fallback for dev or deployments that defer execution of the head script.
  const demo = useRuntimeConfig().app.baseURL === '/m4dash/' || new URLSearchParams(location.search).get('demo') === '1'
  const cached = readBrowserAppearance(demo)
  if (cached) {
    document.documentElement.style.setProperty('--m4-startup-accent', cached.accent)
    document.documentElement.dataset.m4StartupTheme = cached.theme === 'light' || (cached.theme === 'system' && matchMedia('(prefers-color-scheme: light)').matches) ? 'light' : 'dark'
  }
  const motion = window.matchMedia('(prefers-reduced-motion: reduce)')
  let overlay: HTMLElement | null = null
  let splashStyle: HTMLStyleElement | null = null
  let scope: ReturnType<typeof gsap.context> | undefined
  let observer: MutationObserver | undefined
  let watchdog: ReturnType<typeof setTimeout> | undefined
  let frame = 0
  let mounted = false
  let running = false
  let finished = false

  function finish() {
    if (finished) return
    finished = true
    running = false
    observer?.disconnect()
    clearTimeout(watchdog)
    cancelAnimationFrame(frame)
    // Restore original inline properties, including the artwork's computed
    // opacity and transforms. Never reset live metric values or progress widths.
    try { scope?.revert() }
    catch (error) { console.warn('[M4Dash] Startup cleanup:', error) }
    scope = undefined
    overlay?.remove()
    splashStyle?.remove()
    overlay = null
    splashStyle = null
    motion.removeEventListener('change', onMotionChange)
    document.removeEventListener('visibilitychange', onVisibility)
    window.removeEventListener('pagehide', finish)
    window.removeEventListener('m4dash:theme-change', finish)
    window.removeEventListener('pointerdown', onInteraction, true)
    window.removeEventListener('keydown', onInteraction, true)
  }
  function onMotionChange() { if (motion.matches) finish() }
  function onVisibility() { if (document.hidden) finish() }
  function onInteraction(event: Event) {
    if (running && event.isTrusted) finish()
  }

  function startIfReady() {
    if (!mounted || !overlay || finished || running) return
    if (motion.matches || document.hidden) { finish(); return }
    const shell = document.querySelector<HTMLElement>('.shell')
    const main = shell?.querySelector<HTMLElement>('main.content')
    const heading = main?.querySelector<HTMLElement>('.page-heading')
    const cards = Array.from(main?.querySelectorAll<HTMLElement>('.card') ?? [])
      .filter(card => !card.parentElement?.closest('.card'))
    if (!shell || !main || (!heading && !cards.length)) return
    running = true
    observer?.disconnect()
    const splash = overlay
    const compact = window.matchMedia('(max-width: 720px), (max-width: 1000px) and (pointer: coarse)').matches
    const distance = compact ? 16 : 27
    const stagger = compact ? .06 : .085
    const cardDuration = compact ? .56 : .72
    const header = shell.querySelector<HTMLElement>(':scope > header')
    const banner = main.querySelector<HTMLElement>(':scope > .banner')
    const ribbon = shell.querySelector<HTMLElement>(':scope > .ambient-ribbon')
    const footer = shell.querySelector<HTMLElement>(':scope > footer')
    const stage = splash.querySelector<HTMLElement>('.m4-startup-stage')

    try {
      // All from-states are installed behind the opaque splash, before it
      // begins to leave. No flash of fully rendered, unanimated cards.
      scope = gsap.context(() => {}, shell)
      scope.add(() => {
        const tl = gsap.timeline({
          paused: true,
          defaults: { ease: 'power3.out', immediateRender: true },
          onComplete: () => queueMicrotask(finish),
        })

        if (stage) tl.to(stage, {
          y: -22, scale: .965, opacity: 0, duration: .34, ease: 'power2.inOut',
        }, 0)
        // Directional, soft screen reveal; transform/opacity only on the cards.
        tl.to(splash, { opacity: 0, duration: .57, ease: 'power2.inOut' }, .18)
        tl.set(splash, { pointerEvents: 'none' }, .24)
        if (ribbon) tl.from(ribbon, { opacity: 0, duration: .88 }, .15)
        if (header) tl.from(header, { opacity: 0, y: -distance * .65, duration: .60 }, .28)
        if (banner) tl.from(banner, { opacity: 0, y: 9, duration: .46 }, .36)
        if (heading) tl.from(heading, { opacity: 0, y: distance * .65, duration: .58 }, .38)

        cards.forEach((card, index) => {
          const at = .48 + Math.min(index, 10) * stagger
          tl.from(card, {
            opacity: 0, y: distance, scale: compact ? .99 : .985,
            transformOrigin: '50% 12%', duration: cardDuration,
          }, at)
          const art = card.querySelector<HTMLElement>(':scope > .hardware-art')
          if (art) tl.from(art, { opacity: 0, y: 9, duration: .70 }, at + .08)

          const details = Array.from(card.children).filter((element): element is HTMLElement =>
            element instanceof HTMLElement && element.matches(
              '.card-head,.metric-body,.sensor-grid,.device-list,.network-block,.llm-mini,.llm-controls,.aliases-summary,.model-name,.llm-stats,.three-stats,.groups,.provider-grid',
            ),
          ).slice(0, 6)
          if (details.length) tl.from(details, {
            opacity: 0, y: 8, duration: .42, stagger: .032, ease: 'power2.out',
          }, at + .14)

          // A real-data left-to-right reveal, not a fabricated count-up.
          // The SVG paths and reactive progress widths remain owned by Vue.
          const graphs = Array.from(card.querySelectorAll<HTMLElement>('.sparkline, .progress'))
          if (graphs.length) tl.fromTo(graphs,
            { clipPath: 'inset(0% 100% 0% 0%)' },
            { clipPath: 'inset(0% 0% 0% 0%)', duration: .64, stagger: .045, ease: 'power2.inOut' },
            at + .22,
          )
        })
        if (footer) tl.from(footer, { opacity: 0, y: 6, duration: .40 }, .68 + Math.min(cards.length, 10) * stagger)
        tl.play(0)
      })
    } catch (error) {
      console.warn('[M4Dash] Startup motion skipped:', error)
      finish()
    }
  }

  nuxtApp.hook('app:beforeMount', async () => {
    const loader = document.getElementById('m4-startup')
    if (!loader || motion.matches || document.hidden || finished) return
    const draw = loader.querySelector('.m4-startup-draw')
    const elapsed = draw?.getAnimations?.()[0]?.currentTime
    if (typeof elapsed === 'number' && Number.isFinite(elapsed)) {
      const remaining = Math.min(1000, Math.max(0, 1350 - elapsed))
      if (remaining > 0) await new Promise<void>(resolve => setTimeout(resolve, remaining))
    }
    if (!loader.isConnected || motion.matches || document.hidden || finished) return
    const style = loader.nextElementSibling
    if (style instanceof HTMLStyleElement && style.textContent?.includes('#m4-startup')) {
      splashStyle = style
      document.head.appendChild(style)
    }
    // Moving the existing element (not cloning) avoids duplicate SVG IDs.
    overlay = loader
    loader.dataset.handoff = 'true'
    document.body.appendChild(loader)
    motion.addEventListener('change', onMotionChange)
    document.addEventListener('visibilitychange', onVisibility)
    window.addEventListener('pagehide', finish, { once: true })
    window.addEventListener('m4dash:theme-change', finish)
    window.addEventListener('pointerdown', onInteraction, true)
    window.addEventListener('keydown', onInteraction, true)
    // A failed route or interrupted mount must never leave the UI obscured.
    watchdog = setTimeout(finish, 4500)
  })
  nuxtApp.hook('app:mounted', () => {
    mounted = true
    if (!overlay || finished) return
    observer = new MutationObserver(startIfReady)
    observer.observe(document.body, { childList: true, subtree: true })
    frame = requestAnimationFrame(startIfReady)
  })
  nuxtApp.hook('page:finish', startIfReady)
  nuxtApp.hook('page:start', () => { if (running) finish() })
  nuxtApp.hook('app:error', finish)
  if (import.meta.hot) import.meta.hot.dispose(finish)
})
