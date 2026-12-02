import tailwindcss from '@tailwindcss/vite'
import { appearanceHeadScript } from './app/utils/appearanceStorage'

export default defineNuxtConfig({
  ssr: false,
  spaLoadingTemplate: true,
  devtools: { enabled: false },
  css: ['~/assets/main.css'],
  vite: { plugins: [tailwindcss()], server: { allowedHosts: ['dev.m4proxy.ru'] } },
  app: {
    baseURL: process.env.M4DASH_BASE_URL || '/m4dash/',
    head: { script: [{ key: 'm4dash-appearance', innerHTML: appearanceHeadScript, tagPosition: 'head', tagPriority: 'critical' }], title: 'M4Dash · System Monitor', htmlAttrs: { lang: 'ru' }, meta: [{ name: 'viewport', content: 'width=device-width, initial-scale=1' }], link: [{ rel: 'icon', href: '/favicon.ico' }] },
  },
  nitro: { prerender: { routes: ['/', '/layout', '/llm', '/settings'] } },
  typescript: { strict: true }
})
