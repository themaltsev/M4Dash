import { gsap } from 'gsap'
import { nextTick } from 'vue'

// Route motion is independent of the full-document SVG/GSAP intro.
// Nuxt pages use fragments, so animate their actual DOM after Suspense
// resolves instead of applying Vue's single-root Transition to NuxtPage.
export default defineNuxtPlugin((nuxtApp) => {
  const router = useRouter()
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)')
  let mounted = false
  let pendingPath: string | null = null
  let scope: ReturnType<typeof gsap.context> | undefined
  let watchdog: ReturnType<typeof setTimeout> | undefined
  let generation = 0
  let disposed = false

  function clearMotion() {
    generation++
    clearTimeout(watchdog)
    watchdog = undefined
    const previous = scope
    scope = undefined
    previous?.revert()
  }

  function interrupt() {
    pendingPath = null
    clearMotion()
  }

  function enter(path: string) {
    if (disposed || !mounted || pendingPath !== path || router.currentRoute.value.path !== path) return
    pendingPath = null
    clearMotion()
    // The boot timeline already owns the initial document reveal.
    if (reduced.matches || document.hidden || document.getElementById('m4-startup')) return
    const main = document.querySelector<HTMLElement>('.shell > main.content')
    if (!main) return
    const heading = main.querySelector<HTMLElement>('.page-heading')
    const panels = [...main.querySelectorAll<HTMLElement>(
      '.card, .signature-alias-group, .names-alias-groups > .empty',
    )]
      .filter(el => !el.parentElement?.closest('.card, .signature-alias-group') && el.getClientRects().length > 0)
      .filter(el => { const r = el.getBoundingClientRect(); return r.bottom >= -120 && r.top <= window.innerHeight + 120 })
    if (!heading && !panels.length) return

    const compact = window.matchMedia('(max-width: 720px), (max-width: 1000px) and (pointer: coarse)').matches
    const step = compact ? .045 : .07
    const distance = compact ? 12 : 21
    const token = generation
    // Keep the whole transition around a second even on longer pages.
    const settle = () => { if (token === generation) clearMotion() }

    try {
      scope = gsap.context(() => {}, main)
      scope.add(() => {
        const tl = gsap.timeline({
          paused: true,
          defaults: { ease: 'power3.out', immediateRender: true },
          onComplete: () => queueMicrotask(settle),
        })

        if (heading) {
          const eyebrow = heading.querySelector<HTMLElement>('.eyebrow')
          const title = heading.querySelector<HTMLElement>('h1')
          const subtitle = heading.querySelector<HTMLElement>('p')
          const meta = heading.querySelector<HTMLElement>('.hero-meta')
          const count = heading.querySelector<HTMLElement>('.alias-count')
          const parts = [eyebrow, title, subtitle, meta, count].filter((el): el is HTMLElement => el !== null)
          if (parts.length) tl.from(parts, {
            opacity: 0, y: 9, duration: .36, stagger: .035,
          }, 0)
          else tl.from(heading, { opacity: 0, y: 9, duration: .36 }, 0)
        }

        panels.forEach((card, index) => {
          const at = .09 + Math.min(index, 8) * step
          // Lift entire cards in reading order; never animate grid geometry,
          // data values, CSS theme properties or user-controlled widths.
          tl.from(card, {
            opacity: 0, y: distance, scale: compact ? .994 : .988,
            transformOrigin: '50% 15%', duration: compact ? .39 : .48,
          }, at)

          const art = card.querySelector<HTMLElement>(':scope > .hardware-art')
          if (art) tl.from(art, { opacity: 0, duration: .46 }, at + .05)

          const content = card.matches('.signature-alias-group')
            ? [...card.children].filter((el): el is HTMLElement =>
                el instanceof HTMLElement && el.matches('h3,.signature-alias-row') && el.getClientRects().length > 0,
              )
            : [...card.children].filter((el): el is HTMLElement =>
                el instanceof HTMLElement && el.matches(
                  '.card-head,.metric-body,.sensor-grid,.device-list,.network-block,.llm-mini,.llm-controls,.aliases-summary,.model-name,.llm-stats,.three-stats,.groups,.provider-grid,.taskbar-preview,.table-scroll,fieldset',
                ) && el.getClientRects().length > 0,
              ).slice(0, 5)
          if (content.length) tl.from(content, {
            opacity: 0, y: 5, duration: .31, stagger: .018, ease: 'power2.out',
          }, at + .065)

          const charts = [...card.querySelectorAll<HTMLElement>('.sparkline,.progress')]
            .filter(el => el.getClientRects().length > 0)
          if (charts.length) tl.fromTo(charts,
            { clipPath: 'inset(0% 100% 0% 0%)' },
            { clipPath: 'inset(0% 0% 0% 0%)', duration: .43, ease: 'power2.inOut', stagger: .025 },
            at + .14,
          )
        })

        // Start states are installed within the same render turn.
        tl.play(0)
      })
      watchdog = setTimeout(settle, 1800)
    } catch (error) {
      console.warn('[M4Dash] Route motion skipped:', error)
      clearMotion()
    }
  }

  const removeRouteHook = router.afterEach((to, from, failure) => {
    if (failure || !mounted || to.path === from.path) return
    clearMotion()
    pendingPath = to.path
  })
  nuxtApp.hook('app:mounted', () => { mounted = true })
  nuxtApp.hook('page:finish', async () => {
    const path = pendingPath
    if (!path) return
    // Vue has committed the resolved route by page:finish; nextTick also
    // flushes any queued child updates before we select its cards.
    await nextTick()
    enter(path)
  })
  nuxtApp.hook('app:error', interrupt)
  function onMotionChange() { if (reduced.matches) interrupt() }
  function onVisibility() { if (document.hidden) interrupt() }
  function onInteraction(event: Event) {
    // Do not delay a user trying to edit a form while a card is entering.
    if (scope && event.isTrusted) clearMotion()
  }
  reduced.addEventListener('change', onMotionChange)
  document.addEventListener('visibilitychange', onVisibility)
  window.addEventListener('pagehide', interrupt)
  window.addEventListener('pointerdown', onInteraction, true)
  window.addEventListener('keydown', onInteraction, true)
  if (import.meta.hot) import.meta.hot.dispose(() => {
    disposed = true
    interrupt()
    removeRouteHook()
    reduced.removeEventListener('change', onMotionChange)
    document.removeEventListener('visibilitychange', onVisibility)
    window.removeEventListener('pagehide', interrupt)
    window.removeEventListener('pointerdown', onInteraction, true)
    window.removeEventListener('keydown', onInteraction, true)
  })
})
