<template>
  <svg :viewBox="`0 0 ${width} ${height}`" class="sparkline-svg">
    <defs>
      <linearGradient :id="gradientId" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0%" :stop-color="color" :stop-opacity="0.3" />
        <stop offset="100%" :stop-color="color" :stop-opacity="0" />
      </linearGradient>
    </defs>
    <path
      :d="areaPath"
      :fill="`url(#${gradientId})`"
      class="sparkline-area"
    />
    <path
      :d="linePath"
      :stroke="color"
      :stroke-width="2"
      fill="none"
      class="sparkline-line"
    />
  </svg>
</template>

<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps<{
  data: number[]
  color: string
  width?: number
  height?: number
}>()

const width = props.width || 280
const height = props.height || 40
const gradientId = `sparkline-${Math.random().toString(36).slice(2, 8)}`

const min = computed(() => Math.min(...props.data, 0))
const max = computed(() => Math.max(...props.data, 1))
const range = computed(() => max.value - min.value || 1)

const points = computed(() => {
  if (props.data.length === 0) return []
  const step = width / (props.data.length - 1 || 1)
  return props.data.map((v, i) => ({
    x: i * step,
    y: height - ((v - min.value) / range.value) * height,
  }))
})

const linePath = computed(() => {
  if (points.value.length === 0) return ''
  return points.value.map((p, i) => `${i === 0 ? 'M' : 'L'} ${p.x} ${p.y}`).join(' ')
})

const areaPath = computed(() => {
  if (points.value.length === 0) return ''
  const line = linePath.value
  return `${line} L ${width} ${height} L 0 ${height} Z`
})
</script>

<style scoped>
.sparkline-svg {
  width: 100%;
  height: 100%;
}

.sparkline-area {
  opacity: 0.5;
}

.sparkline-line {
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
