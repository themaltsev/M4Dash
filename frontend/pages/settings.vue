<template>
  <div class="settings-page">
    <div class="settings-header">
      <button class="glass-button" @click="navigateTo('/')">
        <LucideArrowLeft class="w-4 h-4" />
        Назад
      </button>
      <h1 class="title">Настройки</h1>
    </div>

    <div class="settings-grid">
      <!-- Appearance -->
      <div class="glass-card">
        <h3 class="section-title">Внешний вид</h3>

        <div class="setting-row">
          <label class="setting-label">Тема</label>
          <select v-model="settings.theme_mode" @change="saveSetting('theme_mode', $event)" class="glass-input">
            <option value="system">Системная</option>
            <option value="dark">Тёмная</option>
            <option value="light">Светлая</option>
          </select>
        </div>

        <div class="setting-row">
          <label class="setting-label">Язык</label>
          <select v-model="settings.language" @change="saveSetting('language', $event)" class="glass-input">
            <option value="ru">Русский</option>
            <option value="en">English</option>
          </select>
        </div>

        <div class="setting-row">
          <label class="setting-label">Цвет акцента</label>
          <div class="accent-picker">
            <div
              v-for="color in accentColors"
              :key="color"
              class="swatch"
              :class="{ active: settings.accent_color[0] === color[0] && settings.accent_color[1] === color[1] && settings.accent_color[2] === color[2] }"
              :style="{ background: color }"
              @click="saveSetting('accent_color', color)"
            />
          </div>
        </div>

        <div class="setting-row">
          <label class="setting-label">Прозрачность поверхности</label>
          <input
            type="range"
            min="0"
            max="100"
            :value="Math.round(settings.surface_opacity * 100)"
            @input="saveSetting('surface_opacity', $event.target.value / 100)"
            class="glass-slider"
          />
          <span class="setting-value">{{ Math.round(settings.surface_opacity * 100) }}%</span>
        </div>

        <div class="setting-row">
          <label class="setting-label">Интенсивность стекла</label>
          <input
            type="range"
            min="0"
            max="100"
            :value="Math.round(settings.glass_intensity * 100)"
            @input="saveSetting('glass_intensity', $event.target.value / 100)"
            class="glass-slider"
          />
          <span class="setting-value">{{ Math.round(settings.glass_intensity * 100) }}%</span>
        </div>

        <div class="setting-row">
          <label class="setting-label">Тип фона</label>
          <select v-model="settings.backdrop_type" @change="saveSetting('backdrop_type', $event)" class="glass-input">
            <option value="auto">Авто</option>
            <option value="none">Нет</option>
            <option value="glass">Стекло</option>
            <option value="acrylic">Acrylic</option>
            <option value="mica">Mica</option>
            <option value="solid">Сплошной</option>
          </select>
        </div>
      </div>

      <!-- Performance -->
      <div class="glass-card">
        <h3 class="section-title">Производительность</h3>

        <div class="setting-row">
          <label class="setting-label">Частота обновления (мс)</label>
          <input
            type="number"
            min="100"
            max="5000"
            step="100"
            v-model.number="settings.refresh_ms"
            @change="saveSetting('refresh_ms', $event)"
            class="glass-input"
          />
          <span class="setting-value">{{ settings.refresh_ms }} мс</span>
        </div>

        <div class="setting-row">
          <label class="setting-label">Единица скорости</label>
          <select v-model="settings.speed_unit" @change="saveSetting('speed_unit', $event)" class="glass-input">
            <option value="tps">t/s</option>
            <option value="ms">мс/токен</option>
          </select>
        </div>
      </div>

      <!-- LLM -->
      <div class="glass-card">
        <h3 class="section-title">LLM</h3>

        <div class="setting-row">
          <label class="setting-label">Провайдер</label>
          <select v-model="settings.llm_provider" @change="saveSetting('llm_provider', $event)" class="glass-input">
            <option value="rusting_strata">RustingStrata</option>
            <option value="lm_studio">LM Studio</option>
            <option value="none">Нет</option>
          </select>
        </div>

        <div class="setting-row">
          <label class="setting-label">Адрес API</label>
          <input
            type="text"
            v-model="settings.llm_api_url"
            @change="saveSetting('llm_api_url', $event)"
            class="glass-input"
            placeholder="http://127.0.0.1:18082"
          />
        </div>

        <div class="setting-row">
          <label class="setting-label">Размер контекста</label>
          <input
            type="number"
            v-model.number="settings.llm_ctx_size"
            @change="saveSetting('llm_ctx_size', $event)"
            class="glass-input"
          />
          <span class="setting-value">{{ settings.llm_ctx_size }}</span>
        </div>
      </div>

      <!-- System -->
      <div class="glass-card">
        <h3 class="section-title">Система</h3>

        <div class="setting-row">
          <label class="setting-label">Автозапуск</label>
          <div class="glass-toggle" :class="{ active: settings.autostart }" @click="saveSetting('autostart', !settings.autostart)">
            <div class="knob" />
          </div>
        </div>

        <div class="setting-row">
          <label class="setting-label">Показывать трей</label>
          <div class="glass-toggle" :class="{ active: settings.show_tray }" @click="saveSetting('show_tray', !settings.show_tray)">
            <div class="knob" />
          </div>
        </div>

        <div class="setting-row">
          <label class="setting-label">Показывать таскбар</label>
          <div class="glass-toggle" :class="{ active: settings.show_taskbar }" @click="saveSetting('show_taskbar', !settings.show_taskbar)">
            <div class="knob" />
          </div>
        </div>

        <div class="setting-row">
          <label class="setting-label">Версия</label>
          <span class="setting-value">{{ version }}</span>
        </div>

        <div class="setting-row">
          <label class="setting-label">Платформа</label>
          <span class="setting-value">{{ platform }}</span>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { LucideArrowLeft } from 'lucide-vue-next'

const apiBase = useRuntimeConfig().public.apiBase
const version = useRuntimeConfig().public.version

const settings = ref<any>({
  theme_mode: 'system',
  language: 'ru',
  accent_color: [255, 138, 0],
  surface_opacity: 0.85,
  glass_intensity: 0.5,
  backdrop_type: 'auto',
  refresh_ms: 1000,
  speed_unit: 'tps',
  llm_provider: 'rusting_strata',
  llm_api_url: 'http://127.0.0.1:18082',
  llm_ctx_size: 190464,
  autostart: false,
  show_tray: true,
  show_taskbar: true,
})

const platform = ref('')

const accentColors = [
  [255, 138, 0],   // Amber
  [255, 82, 82],   // Red
  [50, 199, 107],  // Green
  [79, 195, 247],  // Blue
  [186, 104, 200], // Purple
  [255, 180, 100], // Orange
  [255, 235, 59],  // Yellow
  [0, 230, 118],   // Teal
]

async function loadSettings() {
  try {
    const res = await fetch(`${apiBase}/settings`)
    const data = await res.json()
    settings.value = data.settings
  } catch (e) {
    console.error('Failed to load settings:', e)
  }
}

async function saveSetting(key: string, value: any) {
  try {
    const patch: any = {}
    patch[key] = value
    await fetch(`${apiBase}/settings`, {
      method: 'PATCH',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(patch),
    })
    await loadSettings()
  } catch (e) {
    console.error('Failed to save setting:', e)
  }
}

onMounted(async () => {
  await loadSettings()
  try {
    const res = await fetch(`${apiBase}/platform`)
    const data = await res.json()
    platform.value = data.platform
  } catch {}
})
</script>

<style scoped>
.settings-page {
  max-width: 1200px;
  margin: 0 auto;
  padding: 24px;
}

.settings-header {
  display: flex;
  align-items: center;
  gap: 16px;
  margin-bottom: 32px;
  padding-bottom: 24px;
  border-bottom: 1px solid var(--m4-border);
}

.title {
  font-size: 24px;
  font-weight: 700;
  color: var(--m4-text);
}

.settings-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
  gap: 24px;
}

.section-title {
  font-size: 16px;
  font-weight: 600;
  color: var(--m4-text-dim);
  margin-bottom: 16px;
  padding-bottom: 8px;
  border-bottom: 1px solid var(--m4-border);
}

.setting-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  margin-bottom: 16px;
}

.setting-label {
  font-size: 14px;
  color: var(--m4-text-dim);
  min-width: 140px;
}

.setting-value {
  font-size: 13px;
  color: var(--m4-text-muted);
  min-width: 60px;
  text-align: right;
}

.accent-picker {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.swatch {
  width: 28px;
  height: 28px;
  border-radius: 50%;
  cursor: pointer;
  border: 2px solid transparent;
  transition: all 200ms;
}

.swatch:hover {
  transform: scale(1.15);
}

.swatch.active {
  border-color: white;
  transform: scale(1.15);
}

.glass-toggle {
  position: relative;
  width: 44px;
  height: 24px;
  border-radius: 12px;
  background: var(--m4-surface-light);
  cursor: pointer;
  transition: background 200ms;
}

.glass-toggle.active {
  background: var(--m4-accent);
}

.glass-toggle .knob {
  position: absolute;
  top: 2px;
  left: 2px;
  width: 20px;
  height: 20px;
  border-radius: 50%;
  background: white;
  transition: transform 200ms;
}

.glass-toggle.active .knob {
  transform: translateX(20px);
}

.glass-slider {
  flex: 1;
  height: 6px;
  border-radius: 3px;
  background: var(--m4-surface-light);
  appearance: none;
  cursor: pointer;
}

.glass-slider::-webkit-slider-thumb {
  width: 16px;
  height: 16px;
  border-radius: 50%;
  background: var(--m4-accent);
  cursor: pointer;
}
</style>
