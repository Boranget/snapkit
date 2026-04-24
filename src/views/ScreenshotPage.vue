<template>
  <div 
    class="screenshot-page"
    @mousedown="handleMouseDown"
    @mousemove="handleMouseMove"
    @mouseup="handleMouseUp"
  >
    <img 
      v-if="screenshotPath" 
      :src="screenshotPath" 
      class="bg-image" 
      draggable="false"
      @load="onImageLoad"
      @error="onImageError"
    />
    <canvas ref="maskCanvas" class="mask-canvas"></canvas>
    
    <div v-if="!copyMode && isSelectionDone && selection" class="toolbar" :style="toolbarStyle" @mousedown.stop @mouseup.stop>
      <button class="tool-btn" @click.stop="handleCopyClick" title="复制到剪贴板 (Ctrl+C)">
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

    <div v-if="showSuccessToast" class="success-toast">
      ✓ 已复制到剪贴板
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onBeforeUnmount } from 'vue'
import { invoke } from '@tauri-apps/api/core'

interface Selection {
  x: number
  y: number
  width: number
  height: number
}

const emit = defineEmits<{
  close: []
}>()

const maskCanvas = ref<HTMLCanvasElement | null>(null)
const isSelecting = ref(false)
const isSelectionDone = ref(false)
const startPoint = ref({ x: 0, y: 0 })
const endPoint = ref({ x: 0, y: 0 })
const selection = ref<Selection | null>(null)
const screenshotPath = ref('')
const imageLoaded = ref(false)
const copyMode = ref(false)
const showSuccessToast = ref(false)

const toolbarStyle = computed(() => {
  if (!selection.value) return {}
  const top = selection.value.y + selection.value.height + 60
  const shouldShow = !copyMode.value && isSelectionDone.value && selection.value
  console.log('[ScreenshotPage] 工具栏渲染状态:', {
    shouldShow,
    copyMode: copyMode.value,
    isSelectionDone: isSelectionDone.value,
    selection: selection.value,
  })
  return {
    left: `${selection.value.x}px`,
    top: `${Math.min(top, window.innerHeight - 60)}px`,
  }
})

async function initScreenshot() {
  console.log('[ScreenshotPage] 开始初始化截图功能...')
  try {
    const urlParams = new URLSearchParams(window.location.search)
    copyMode.value = urlParams.get('copy') === '1'
    console.log('[ScreenshotPage] copyMode:', copyMode.value)

    console.log('[ScreenshotPage] 调用后端 get_screenshot_data 命令...')
    const result = await invoke<{ success: boolean; path: string; base64_data: string; width: number; height: number }>('get_screenshot_data')
    console.log('[ScreenshotPage] 截图成功，尺寸:', `${result.width}x${result.height}`, 'base64 长度:', result.base64_data?.length)
    
    screenshotPath.value = result.base64_data || ''
    imageLoaded.value = false
    console.log('[ScreenshotPage] 初始化完成')
  } catch (error) {
    console.error('[ScreenshotPage] 截图失败:', error)
  }
}

function onImageLoad() {
  console.log('[ScreenshotPage] 截图图片加载成功')
  imageLoaded.value = true
  
  invoke('show_screenshot_window')
    .then(() => {
      console.log('[ScreenshotPage] 窗口已显示')
    })
    .catch(err => {
      console.error('[ScreenshotPage] 显示窗口失败:', err)
    })
}

function onImageError(error: Event) {
  console.error('[ScreenshotPage] 截图图片加载失败:', error)
}

function handleMouseDown(e: MouseEvent) {
  if (e.button !== 0) return
  e.stopPropagation()
  isSelecting.value = true
  isSelectionDone.value = false
  startPoint.value = { x: e.clientX, y: e.clientY }
  endPoint.value = { x: e.clientX, y: e.clientY }
  selection.value = { x: e.clientX, y: e.clientY, width: 0, height: 0 }
}

function handleMouseMove(e: MouseEvent) {
  e.stopPropagation()
  endPoint.value = { x: e.clientX, y: e.clientY }
  
  if (!isSelecting.value) return
  
  const x = Math.min(startPoint.value.x, endPoint.value.x)
  const y = Math.min(startPoint.value.y, endPoint.value.y)
  const width = Math.abs(endPoint.value.x - startPoint.value.x)
  const height = Math.abs(endPoint.value.y - startPoint.value.y)
  
  selection.value = { x, y, width, height }
  drawMask(x, y, width, height)
}

function handleMouseUp(e: MouseEvent) {
  e.stopPropagation()
  console.log('[ScreenshotPage] handleMouseUp 被调用', {
    isSelecting: isSelecting.value,
    selection: selection.value,
  })
  if (!isSelecting.value) return
  isSelecting.value = false
  if (selection.value && selection.value.width > 5 && selection.value.height > 5) {
    isSelectionDone.value = true
    console.log('[ScreenshotPage] 选区完成，工具栏应该显示', {
      isSelectionDone: isSelectionDone.value,
      copyMode: copyMode.value,
      selection: selection.value,
    })
    
    if (copyMode.value) {
      handleCopy()
    }
  } else {
    console.log('[ScreenshotPage] 选区太小或无效', selection.value)
  }
}

function drawMask(selX: number, selY: number, selW: number, selH: number) {
  const canvas = maskCanvas.value
  if (!canvas) return
  const ctx = canvas.getContext('2d')
  if (!ctx) return
  
  canvas.width = window.innerWidth
  canvas.height = window.innerHeight
  
  ctx.clearRect(0, 0, canvas.width, canvas.height)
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

function handleKeyDown(e: KeyboardEvent) {
  if (e.key === 'Escape') {
    handleCancel()
  }
  if (e.key === 'Enter' && isSelectionDone.value) {
    handleCopy()
  }
}

function handleCancel() {
  emit('close')
}

function getPhysicalSelection(): Selection | null {
  if (!selection.value) return null
  return {
    x: Math.floor(selection.value.x),
    y: Math.floor(selection.value.y),
    width: Math.floor(selection.value.width),
    height: Math.floor(selection.value.height),
  }
}

async function handleCopy() {
  console.log('[ScreenshotPage] 复制按钮被点击')
  const physical = getPhysicalSelection()
  if (!physical) {
    console.error('[ScreenshotPage] 没有有效的选区')
    return
  }
  console.log('[ScreenshotPage] ===== 开始复制流程 =====')
  console.log('[ScreenshotPage] 选区参数:', physical)
  try {
    console.log('[ScreenshotPage] 调用 capture_region_and_copy 命令...')
    await invoke('capture_region_and_copy', {
      x: physical.x,
      y: physical.y,
      width: physical.width,
      height: physical.height,
      screenId: 0,
    })
    console.log('[ScreenshotPage] ✓ 命令执行成功，准备显示提示...')
    showSuccessToast.value = true
    console.log('[ScreenshotPage] ✓ Toast 已显示')
    setTimeout(async () => {
      console.log('[ScreenshotPage] 准备关闭截图窗口...')
      await invoke('close_screenshot_window')
      console.log('[ScreenshotPage] ✓ 窗口关闭命令已发送')
    }, 300)
  } catch (error) {
    console.error('[ScreenshotPage] ✗ 复制失败:', error)
    alert('复制失败：' + JSON.stringify(error))
  }
}

function handleCopyClick(e: MouseEvent) {
  console.log('[ScreenshotPage] ===== 按钮点击事件触发 =====')
  console.log('[ScreenshotPage] 点击事件：', e)
  handleCopy()
}

async function handleSave() {
  const physical = getPhysicalSelection()
  if (!physical) return
  try {
    const savePath = await invoke<string>('screenshot_crop', {
      x: physical.x,
      y: physical.y,
      width: physical.width,
      height: physical.height,
    })
    console.log('Saved to:', savePath)
    handleCancel()
  } catch (error) {
    console.error('Save failed:', error)
  }
}

async function handlePin() {
  const physical = getPhysicalSelection()
  if (!physical) return
  try {
    await invoke('screenshot_crop', {
      x: physical.x,
      y: physical.y,
      width: physical.width,
      height: physical.height,
    })
    handleCancel()
  } catch (error) {
    console.error('Pin failed:', error)
  }
}

async function handleAnnotate() {
  const physical = getPhysicalSelection()
  if (!physical) return
  try {
    const savePath = await invoke<string>('screenshot_crop', {
      x: physical.x,
      y: physical.y,
      width: physical.width,
      height: physical.height,
    })
    console.log('Annotate:', savePath)
    handleCancel()
  } catch (error) {
    console.error('Annotate failed:', error)
  }
}

onMounted(async () => {
  window.addEventListener('keydown', handleKeyDown)
  await initScreenshot()
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', handleKeyDown)
})
</script>

<style scoped>
.screenshot-page {
  position: fixed;
  top: 0;
  left: 0;
  width: 100vw;
  height: 100vh;
  z-index: 9999;
  cursor: crosshair;
  overflow: hidden;
  background: #000;
}

.bg-image {
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  object-fit: fill;
  pointer-events: none;
  user-select: none;
  -webkit-user-select: none;
}

.mask-canvas {
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  pointer-events: none;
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
  z-index: 10000;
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

.success-toast {
  position: fixed;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  padding: 16px 32px;
  background: rgba(0, 0, 0, 0.85);
  color: #4ade80;
  font-size: 18px;
  border-radius: 12px;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.5);
  z-index: 10001;
  animation: fadeIn 0.2s ease-out;
}

@keyframes fadeIn {
  from {
    opacity: 0;
    transform: translate(-50%, -60%);
  }
  to {
    opacity: 1;
    transform: translate(-50%, -50%);
  }
}
</style>
