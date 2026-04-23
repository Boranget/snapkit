<template>
  <div class="magnifier" :style="magnifierStyle">
    <canvas ref="canvas" width="100" height="100" class="magnifier-canvas"></canvas>
    <div class="magnifier-info">
      <div class="color-preview" :style="{ backgroundColor: color }"></div>
      <div class="color-text">{{ color }}</div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, watch, onMounted } from 'vue'

const props = defineProps<{
  x: number
  y: number
  color: string
}>()

const canvas = ref<HTMLCanvasElement | null>(null)
const magnifierSize = 120
const zoomLevel = 8

const magnifierStyle = {
  left: `${props.x + 20}px`,
  top: `${props.y + 20}px`,
}

function drawPixelGrid() {
  if (!canvas.value) return
  const ctx = canvas.getContext('2d')
  if (!ctx) return
  
  ctx.fillStyle = '#1a1a1a'
  ctx.fillRect(0, 0, 100, 100)
  
  ctx.fillStyle = props.color || '#000000'
  ctx.fillRect(10, 10, 80, 80)
  
  ctx.strokeStyle = 'rgba(255, 255, 255, 0.2)'
  ctx.lineWidth = 1
  
  for (let i = 0; i <= 100; i += 20) {
    ctx.beginPath()
    ctx.moveTo(i, 0)
    ctx.lineTo(i, 100)
    ctx.stroke()
    
    ctx.beginPath()
    ctx.moveTo(0, i)
    ctx.lineTo(100, i)
    ctx.stroke()
  }
  
  ctx.strokeStyle = '#ff0000'
  ctx.lineWidth = 2
  ctx.strokeRect(48, 48, 4, 4)
}

watch(() => props.color, () => {
  drawPixelGrid()
})

onMounted(() => {
  drawPixelGrid()
})
</script>

<style scoped>
.magnifier {
  position: fixed;
  width: 120px;
  height: 140px;
  background: rgba(0, 0, 0, 0.85);
  border-radius: 8px;
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.5);
  z-index: 10000;
  pointer-events: none;
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 8px;
}

.magnifier-canvas {
  width: 100px;
  height: 100px;
  border-radius: 4px;
}

.magnifier-info {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 4px;
}

.color-preview {
  width: 16px;
  height: 16px;
  border-radius: 50%;
  border: 2px solid white;
}

.color-text {
  color: white;
  font-size: 11px;
  font-family: monospace;
}
</style>
