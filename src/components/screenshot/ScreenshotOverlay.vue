<template>
  <div
    v-if="isCapturing"
    class="screenshot-overlay"
    @mousedown="handleMouseDown"
    @mousemove="handleMouseMove"
    @mouseup="handleMouseUp"
    @contextmenu.prevent="handleRightClick"
  >
    <canvas ref="maskCanvas" class="mask-canvas"></canvas>
    
    <div v-if="isSelecting && selection" class="selection-info">
      {{ selection.width }} x {{ selection.height }}
      <span v-if="currentColor" class="color-info">颜色: {{ currentColor }}</span>
    </div>

    <div v-if="selection && !isSelecting" class="toolbar" :style="toolbarStyle">
      <button class="tool-btn" @click.stop="handleCopy" title="复制到剪贴板 (Ctrl+C)">
        📋 复制
      </button>
      <button class="tool-btn" @click.stop="handleSave" title="保存 (Ctrl+S)">
        💾 保存
      </button>
      <button class="tool-btn primary" @click.stop="handlePin" title="贴图 (Ctrl+T)">
        📌 贴图
      </button>
      <div class="toolbar-divider"></div>
      <button class="tool-btn" @click.stop="handleAnnotate" title="标注">
        🎨 标注
      </button>
      <button class="tool-btn" @click.stop="handleCancel" title="取消 (Esc)">
        ✕ 取消
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onBeforeUnmount, nextTick } from 'vue'
import { useScreenshotStore } from '@/stores/screenshot'
import Magnifier from './Magnifier.vue'

interface Selection {
  x: number
  y: number
  width: number
  height: number
}

const emit = defineEmits<{
  cancel: []
  save: [selection: Selection]
  copy: [selection: Selection]
  pin: [selection: Selection]
}>()

const screenshotStore = useScreenshotStore()
const isCapturing = computed(() => screenshotStore.isCapturing)
const maskCanvas = ref<HTMLCanvasElement | null>(null)
const isSelecting = ref(false)
const startPoint = ref({ x: 0, y: 0 })
const endPoint = ref({ x: 0, y: 0 })
const selection = ref<Selection | null>(null)
const currentColor = ref('')
let screenImageData: ImageData | null = null

const toolbarStyle = computed(() => {
  if (!selection.value) return {}
  const top = selection.value.y + selection.value.height + 60
  return {
    left: `${selection.value.x}px`,
    top: `${Math.min(top, window.innerHeight - 60)}px`,
  }
})

async function captureScreenForOverlay() {
  try {
    const result = await screenshotStore.captureScreen()
    if (result && result.path) {
      const img = new Image()
      img.onload = () => {
        const canvas = document.createElement('canvas')
        canvas.width = img.width
        canvas.height = img.height
        const ctx = canvas.getContext('2d')
        if (ctx) {
          ctx.drawImage(img, 0, 0)
          screenImageData = ctx.getImageData(0, 0, img.width, img.height)
        }
      }
      img.src = `file://${result.path}`
    }
  } catch (error) {
    console.error('Failed to capture screen for overlay:', error)
  }
}

function getColorAtPosition(x: number, y: number): string {
  if (!screenImageData) return ''
  const pixelX = Math.floor(x)
  const pixelY = Math.floor(y)
  if (pixelX < 0 || pixelY < 0 || pixelX >= screenImageData.width || pixelY >= screenImageData.height) {
    return ''
  }
  const index = (pixelY * screenImageData.width + pixelX) * 4
  const r = screenImageData.data[index]
  const g = screenImageData.data[index + 1]
  const b = screenImageData.data[index + 2]
  return `rgb(${r}, ${g}, ${b})`
}

function handleMouseDown(e: MouseEvent) {
  if (e.button !== 0) return
  isSelecting.value = true
  startPoint.value = { x: e.clientX, y: e.clientY }
  endPoint.value = { x: e.clientX, y: e.clientY }
  selection.value = { x: e.clientX, y: e.clientY, width: 0, height: 0 }
}

function handleMouseMove(e: MouseEvent) {
  endPoint.value = { x: e.clientX, y: e.clientY }
  const color = getColorAtPosition(e.clientX, e.clientY)
  currentColor.value = color
  
  if (!isSelecting.value) return
  
  const x = Math.min(startPoint.value.x, endPoint.value.x)
  const y = Math.min(startPoint.value.y, endPoint.value.y)
  const width = Math.abs(endPoint.value.x - startPoint.value.x)
  const height = Math.abs(endPoint.value.y - startPoint.value.y)
  
  selection.value = { x, y, width, height }
  drawMask(x, y, width, height)
}

function handleMouseUp(e: MouseEvent) {
  if (!isSelecting.value) return
  isSelecting.value = false
  if (e.button === 0 && selection.value && selection.value.width > 2 && selection.value.height > 2) {
    // Selection complete, show toolbar
  }
}

function handleRightClick() {
  emit('cancel')
}

function drawMask(selX: number, selY: number, selW: number, selH: number) {
  if (!maskCanvas.value) return
  const canvas = maskCanvas.value
  const ctx = canvas.getContext('2d')
  if (!ctx) return
  
  canvas.width = window.innerWidth
  canvas.height = window.innerHeight
  
  ctx.fillStyle = 'rgba(0, 0, 0, 0.5)'
  ctx.fillRect(0, 0, canvas.width, canvas.height)
  
  if (selW > 0 && selH > 0) {
    ctx.clearRect(selX, selY, selW, selH)
    
    ctx.strokeStyle = '#409cff'
    ctx.lineWidth = 2
    ctx.strokeRect(selX, selY, selW, selH)
    
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.8)'
    ctx.lineWidth = 1
    ctx.strokeRect(selX - 1, selY - 1, selW + 2, selH + 2)
  }
}

async function handleCopy() {
  if (!selection.value) return
  emit('copy', selection.value)
}

function handleSave() {
  if (!selection.value) return
  emit('save', selection.value)
}

function handlePin() {
  if (!selection.value) return
  emit('pin', selection.value)
}

function handleAnnotate() {
  if (!selection.value) return
  console.log('Annotate:', selection.value)
  emit('save', selection.value)
}

function handleCancel() {
  emit('cancel')
}

function handleKeyDown(e: KeyboardEvent) {
  if (e.key === 'Escape') {
    emit('cancel')
  }
  if (e.key === 'Enter' && selection.value && !isSelecting.value) {
    emit('save', selection.value)
  }
}

onMounted(async () => {
  window.addEventListener('keydown', handleKeyDown)
  await nextTick()
  await captureScreenForOverlay()
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', handleKeyDown)
})
</script>

<style scoped>
.screenshot-overlay {
  position: fixed;
  top: 0;
  left: 0;
  width: 100vw;
  height: 100vh;
  z-index: 9999;
  cursor: crosshair;
}

.mask-canvas {
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  pointer-events: none;
}

.selection-info {
  position: absolute;
  top: 20px;
  left: 50%;
  transform: translateX(-50%);
  padding: 8px 16px;
  background: rgba(0, 0, 0, 0.8);
  color: white;
  font-size: 14px;
  border-radius: 4px;
  pointer-events: none;
  display: flex;
  gap: 12px;
}

.color-info {
  color: #409cff;
}

.toolbar {
  position: absolute;
  display: flex;
  gap: 4px;
  padding: 8px;
  background: rgba(30, 30, 30, 0.95);
  border-radius: 8px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.4);
  pointer-events: auto;
}

.tool-btn {
  padding: 8px 16px;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: white;
  cursor: pointer;
  font-size: 14px;
  transition: all 0.2s;
  white-space: nowrap;
}

.tool-btn:hover {
  background: rgba(255, 255, 255, 0.1);
}

.tool-btn.primary {
  background: rgba(64, 156, 255, 0.6);
}

.tool-btn.primary:hover {
  background: rgba(64, 156, 255, 0.8);
}

.toolbar-divider {
  width: 1px;
  height: 32px;
  background: rgba(255, 255, 255, 0.2);
}
</style>
