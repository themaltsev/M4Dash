export default defineNuxtConfig({
  ssr: false,
  devtools: { enabled: false },
  css: ['~/assets/main.css'],
  app: { head: { title: 'M4Dash · System Monitor', htmlAttrs: { lang: 'ru' }, meta: [{ name: 'viewport', content: 'width=device-width, initial-scale=1' }], link: [{ rel: 'icon', href: '/favicon.ico' }] } },
  nitro: { prerender: { routes: ['/', '/layout', '/llm', '/settings'] } },
  typescript: { strict: true }
})
