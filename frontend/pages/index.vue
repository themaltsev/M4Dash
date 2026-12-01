<template>
  <div class="dashboard">
    <!-- Header -->
    <header class="dashboard-header">
      <div class="header-left">
        <img src="/icons/M4Dash.svg" alt="M4Dash" class="logo" />
        <h1 class="title">M4Dash</h1>
        <span class="version">{{ version }}</span>
      </div>
      <div class="header-right">
        <button class="glass-button" @click="refresh">
          <LucideRefresh class="w-4 h-4" />
          Обновить
        </button>
        <button class="glass-button" @click="openSettings">
          <LucideSettings class="w-4 h-4" />
          Настройки
        </button>
      </div>
    </header>

    <!-- Main Grid -->
    <div class="bento-grid">
      <!-- CPU Card -->
      <div class="glass-card metric-card">
        <div class="card-header">
          <LucideCpu class="w-5 h-5 text-accent" />
          <span class="card-title">Процессор</span>
        </div>
        <div class="metric-value">{{ cpuUsage }}%</div>
        <div class="metric-label">{{ cpuName }}</div>
        <div class="progress-bar">
          <div class="fill" :style="{ width: cpuUsage + '%' }" />
        </div>
        <div class="metric-details">
          <span>Частота: {{ cpuFreq }} МГц</span>
          <span>Потоки: {{ cpuThreads }}</span>
        </div>
        <div class="sparkline">
          <Sparkline :data="cpuHistory" :color="'#FF8A00'" />
        </div>
      </div>

      <!-- GPU Card -->
      <div class="glass-card metric-card">
        <div class="card-header">
          <LucideMonitor class="w-5 h-5 text-accent" />
          <span class="card-title">Видеокарта</span>
        </div>
        <div class="metric-value">{{ gpuUtil }}%</div>
        <div class="metric-label">{{ gpuName || 'Не обнаружена' }}</div>
        <div class="progress-bar">
          <div class="fill" :style="{ width: gpuUtil + '%' }" />
        </div>
        <div class="metric-details">
          <span>Темп: {{ gpuTemp }}°C</span>
          <span v-if="vramUsed">VRAM: {{ vramUsed }}/{{ vramTotal }} МБ</span>
        </div>
        <div class="sparkline">
          <Sparkline :data="gpuHistory" :color="'#FF5252'" />
        </div>
      </div>

      <!-- RAM Card -->
      <div class="glass-card metric-card">
        <div class="card-header">
          <LucideDatabase class="w-5 h-5 text-accent" />
          <span class="card-title">Оперативная память</span>
        </div>
        <div class="metric-value">{{ ramUsed }}/{{ ramTotal }} ГБ</div>
        <div class="metric-label">{{ ramPct }}% использовано</div>
        <div class="progress-bar">
          <div class="fill" :style="{ width: ramPct + '%' }" />
        </div>
        <div class="metric-details">
          <span>Доступно: {{ ramFree }} ГБ</span>
        </div>
        <div class="sparkline">
          <Sparkline :data="ramHistory" :color="'#32C76B'" />
        </div>
      </div>

      <!-- LLM Card -->
      <div class="glass-card metric-card">
        <div class="card-header">
          <LucideBrain class="w-5 h-5 text-accent" />
          <span class="card-title">LLM</span>
        </div>
        <div class="metric-value">{{ llmSpeed }} t/s</div>
        <div class="metric-label">{{ llmModel || 'Не подключено' }}</div>
        <div class="metric-details">
          <span class="status-badge" :class="llmPhaseClass">
            {{ llmPhaseLabel }}
          </span>
          <span v-if="llmPrefill > 0">Prefill: {{ llmPrefill }} t/s</span>
          <span v-if="llmDecode > 0">Decode: {{ llmDecode }} t/s</span>
        </div>
        <div class="sparkline">
          <Sparkline :data="llmHistory" :color="'#FFB454'" />
        </div>
      </div>

      <!-- Network Card -->
      <div class="glass-card metric-card">
        <div class="card-header">
          <LucideNetwork class="w-5 h-5 text-accent" />
          <span class="card-title">Сеть</span>
        </div>
        <div class="metric-details">
          <div class="net-row">
            <LucideArrowDown class="w-4 h-4 text-[var(--m4-success)]" />
            <span>{{ netRx }} МБ/с</span>
          </div>
          <div class="net-row">
            <LucideArrowUp class="w-4 h-4 text-[var(--m4-warning)]" />
            <span>{{ netTx }} МБ/с</span>
          </div>
        </div>
        <div class="sparkline">
          <Sparkline :data="netRxHistory" :color="'#32C76B'" />
        </div>
      </div>

      <!-- Disks Card -->
      <div class="glass-card metric-card">
        <div class="card-header">
          <LucideHardDrive class="w-5 h-5 text-accent" />
          <span class="card-title">Диски</span>
        </div>
        <div class="metric-details">
          <div v-for="disk in disks" :key="disk.id" class="disk-row">
            <span class="disk-name">{{ disk.name }}</span>
            <span class="disk-size">{{ disk.total }} ГБ</span>
            <div class="progress-bar">
              <div class="fill" :style="{ width: disk.usedPct + '%' }" />
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Taskbar Preview -->
    <div class="taskbar-section">
      <h3 class="section-title">Системный трей</h3>
      <div class="taskbar-preview">
        <div class="taskbar-item">
          <div class="dot" :class="cpuDotClass" />
          <span>CPU: {{ cpuUsage }}%</span>
        </div>
        <div class="taskbar-item">
          <div class="dot" :class="gpuDotClass" />
          <span>GPU: {{ gpuUtil }}%</span>
        </div>
        <div class="taskbar-item">
          <div class="dot" :class="ramDotClass" />
          <span>RAM: {{ ramPct }}%</span>
        </div>
        <div class="taskbar-item">
          <div class="dot" :class="llmDotClass" />
          <span>LLM: {{ llmSpeed }} t/s</span>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue'
import { LucideCpu, LucideMonitor, LucideDatabase, LucideBrain, LucideNetwork, LucideHardDrive, LucideRefresh, LucideSettings, LucideArrowDown, LucideArrowUp } from 'lucide-vue-next'
import Sparkline from '~/components/Sparkline.vue'

const version = useRuntimeConfig().public.version
const apiBase = useRuntimeConfig().public.apiBase

// State
const cpuUsage = ref(0)
const cpuName = ref('')
const cpuFreq = ref(0)
const cpuThreads = ref(0)
const gpuUtil = ref(0)
const gpuName = ref('')
const gpuTemp = ref(0)
const vramUsed = ref(0)
const vramTotal = ref(0)
const ramUsed = ref(0)
const ramTotal = ref(0)
const ramPct = ref(0)
const llmSpeed = ref(0)
const llmPrefill = ref(0)
const llmDecode = ref(0)
const llmModel = ref('')
const llmPhase = ref('')
const netRx = ref(0)
const netTx = ref(0)
const disks = ref<any[]>([])

// History buffers
const cpuHistory = ref<number[]>([])
const gpuHistory = ref<number[]>([])
const ramHistory = ref<number[]>([])
const llmHistory = ref<number[]>([])
const netRxHistory = ref<number[]>([])

const SSE_URL = `${apiBase}/events`
let eventSource: EventSource | null = null

async function fetchStatus() {
  try {
    const res = await fetch(`${apiBase}/status`)
    const data = await res.json()
    const s = data.snapshot
    const e = data.extra
    const l = data.llm

    cpuUsage.value = s.cpu_usage
    cpuName.value = s.snapshot?.cpu_name || ''
    cpuFreq.value = s.cpu_frequency_mhz
    cpuThreads.value = s.cpu_threads
    gpuUtil.value = s.gpu_utilization_pct || 0
    gpuName.value = s.gpu_name || ''
    gpuTemp.value = s.gpu_temp || 0
    vramUsed.value = s.vram_used_mb || 0
    vramTotal.value = s.vram_total_mb || 0
    ramUsed.value = s.ram_used_gb
    ramTotal.value = s.ram_total_gb
    ramPct.value = (s.ram_used_gb / s.ram_total_gb * 100).toFixed(1)
    llmSpeed.value = l.speed_tps
    llmPrefill.value = l.prefill_tps
    llmDecode.value = l.decode_tps
    llmModel.value = l.model
    llmPhase.value = l.phase
    netRx.value = s.networks?.[0]?.received_bytes_per_sec || 0
    netTx.value = s.networks?.[0]?.sent_bytes_per_sec || 0
    disks.value = s.disks?.map((d: any) => ({
      id: d.id,
      name: d.name,
      total: (d.total_bytes / 1_073_741_824).toFixed(0),
      usedPct: 0,
    })) || []

    // Update history
    cpuHistory.value.push(cpuUsage.value)
    gpuHistory.value.push(gpuUtil.value)
    ramHistory.value.push(ramPct.value)
    llmHistory.value.push(llmSpeed.value)
    netRxHistory.value.push(netRx.value)

    // Keep max 60 points
    const max = 60
    if (cpuHistory.value.length > max) cpuHistory.value.shift()
    if (gpuHistory.value.length > max) gpuHistory.value.shift()
    if (ramHistory.value.length > max) ramHistory.value.shift()
    if (llmHistory.value.length > max) llmHistory.value.shift()
    if (netRxHistory.value.length > max) netRxHistory.value.shift()
  } catch (e) {
    console.error('Failed to fetch status:', e)
  }
}

function openSettings() {
  navigateTo('/settings')
}

function refresh() {
  fetchStatus()
}

// SSE connection
function connectSSE() {
  eventSource = new EventSource(SSE_URL)
  eventSource.onmessage = (event) => {
    const data = JSON.parse(event.data)
    if (data.type === 'sensors') {
      fetchStatus()
    }
  }
  eventSource.onerror = () => {
    console.warn('SSE connection lost, reconnecting...')
    setTimeout(connectSSE, 5000)
  }
}

// Computed
const cpuDotClass = computed(() => cpuUsage.value > 90 ? 'error' : cpuUsage.value > 70 ? 'warning' : 'active')
const gpuDotClass = computed(() => gpuUtil.value > 90 ? 'error' : gpuUtil.value > 70 ? 'warning' : 'active')
const ramDotClass = computed(() => ramPct.value > 90 ? 'error' : ramPct.value > 70 ? 'warning' : 'active')
const llmDotClass = computed(() => llmPhase.value === 'tg' ? 'active' : llmPhase.value === 'pp' ? 'warning' : 'idle')
const llmPhaseClass = computed(() => {
  if (llmPhase.value === 'tg') return 'active'
  if (llmPhase.value === 'pp') return 'idle'
  return 'idle'
})
const llmPhaseLabel = computed(() => {
  if (llmPhase.value === 'tg') return 'Генерация'
  if (llmPhase.value === 'pp') return 'Префильтр'
  return 'Ожидание'
})

onMounted(() => {
  fetchStatus()
  connectSSE()
})

onUnmounted(() => {
  eventSource?.close()
})
</script>

<style scoped>
.dashboard {
  max-width: 1400px;
  margin: 0 auto;
  padding: 24px;
}

.dashboard-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 32px;
  padding-bottom: 24px;
  border-bottom: 1px solid var(--m4-border);
}

.header-left {
  display: flex;
  align-items: center;
  gap: 12px;
}

.logo {
  width: 32px;
  height: 32px;
}

.title {
  font-size: 24px;
  font-weight: 700;
  color: var(--m4-text);
}

.version {
  font-size: 12px;
  color: var(--m4-text-muted);
  background: var(--m4-surface);
  padding: 2px 8px;
  border-radius: 4px;
}

.header-right {
  display: flex;
  gap: 8px;
}

.card-header {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 8px;
}

.card-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--m4-text-dim);
}

.metric-details {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  font-size: 12px;
  color: var(--m4-text-dim);
}

.metric-details span {
  background: var(--m4-surface-light);
  padding: 2px 8px;
  border-radius: 4px;
}

.sparkline {
  margin-top: 12px;
}

.taskbar-section {
  margin-top: 32px;
}

.section-title {
  font-size: 16px;
  font-weight: 600;
  color: var(--m4-text-dim);
  margin-bottom: 12px;
}

.taskbar-preview {
  display: flex;
  gap: 24px;
  padding: 16px;
  background: var(--m4-surface);
  border-radius: 12px;
  border: 1px solid var(--m4-border);
}

.taskbar-item {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  color: var(--m4-text-dim);
}

.taskbar-item .dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
}

.taskbar-item .dot.active {
  background: var(--m4-success);
}

.taskbar-item .dot.warning {
  background: var(--m4-warning);
}

.taskbar-item .dot.error {
  background: var(--m4-error);
}

.taskbar-item .dot.idle {
  background: var(--m4-text-muted);
}

.disk-row {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 8px;
}

.disk-name {
  font-size: 13px;
  color: var(--m4-text);
  min-width: 120px;
}

.disk-size {
  font-size: 12px;
  color: var(--m4-text-muted);
  margin-left: auto;
}

.net-row {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-bottom: 4px;
}
</style>
