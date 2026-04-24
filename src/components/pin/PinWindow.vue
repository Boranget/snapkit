<template>
  <div
    class="pin-window"
    :style="pinWindowStyle"
    @mousedown="handleMouseDown"
    @wheel="handleWheel"
    @dblclick="handleDoubleClick"
  >
    <div
      v-if="showTitleBar || isHovered"
      class="title-bar"
      @mouseenter="isHovered = true"
      @mouseleave="isHovered = false"
    >
      <div class="title-bar-controls">
        <button class="control-btn" @click="rotate(-90)" title="逆时针旋转 (2)">↺</button>
        <button class="control-btn" @click="rotate(90)" title="顺时针旋转 (1)">↻</button>
        <button class="control-btn" @click="flipHorizontal" title="水平翻转 (3)">↔</button>
        <button class="control-btn" @click="flipVertical" title="垂直翻转 (4)">↕</button>
        <div class="control-divider"></div>
        <button class="control-btn" @click="decreaseOpacity" title="降低透明度">🔽</button>
        <button class="control-btn" @click="increaseOpacity" title="增加透明度">🔼</button>
        <div class="control-divider"></div>
        <button class="control-btn" @click="toggleClickThrough" :class="{ active: clickThrough }" title="鼠标穿透">🖱️</button>
        <button class="control-btn" @click="minimize" title="缩略图模式">📋</button>
        <div class="control-divider"></div>
        <button class="control-btn close-btn" @click="close" title="关闭 (Esc)">✕</button>
      </div>
    </div>

    <div class="content-area" :style="contentStyle">
      <img v-if="imageSrc" :src="imageSrc" class="pin-image" draggable="false" />
      <div v-else class="pin-placeholder">
        <slot></slot>
      </div>
    </div>

    <div v-if="isResizing" class="resize-indicator">
      {{ Math.round(scale * 100) }}%
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onBeforeUnmount } from 'vue'

const props = defineProps<{
  imageSrc?: string | null
  x?: number
  y?: number
  initialWidth?: number
  initialHeight?: number
}>()

const emit = defineEmits<{
  close: []
  minimize: []
}>()

const position = ref({ x: props.x ?? 100, y: props.y ?? 100 })
const rotation = ref(0)
const scale = ref(1)
const opacity = ref(100)
const clickThrough = ref(false)
const isHovered = ref(false)
const showTitleBar = ref(false)
const isResizing = ref(false)
let isDragging = ref(false)
let dragStart = { x: 0, y: 0 }

const pinWindowStyle = computed(() => ({
  left: `${position.value.x}px`,
  top: `${position.value.y}px`,
  opacity: opacity.value / 100,
  pointerEvents: clickThrough.value ? 'none' as const : 'auto' as const,
}))

const contentStyle = computed(() => ({
  transform: `rotate(${rotation.value}deg) scale(${scale.value})`,
}))

function handleMouseDown(e: MouseEvent) {
  if (e.button === 0) {
    isDragging.value = true
    dragStart = { x: e.clientX - position.value.x, y: e.clientY - position.value.y }
    
    const handleMouseMove = (moveEvent: MouseEvent) => {
      if (!isDragging.value) return
      position.value.x = moveEvent.clientX - dragStart.x
      position.value.y = moveEvent.clientY - dragStart.y
    }
    
    const handleMouseUp = () => {
      isDragging.value = false
      document.removeEventListener('mousemove', handleMouseMove)
      document.removeEventListener('mouseup', handleMouseUp)
    }
    
    document.addEventListener('mousemove', handleMouseMove)
    document.addEventListener('mouseup', handleMouseUp)
  }
}

function handleWheel(e: WheelEvent) {
  if (e.ctrlKey) {
    const delta = e.deltaY > 0 ? -5 : 5
    opacity.value = Math.max(0, Math.min(100, opacity.value + delta))
  } else {
    const delta = e.deltaY > 0 ? -0.1 : 0.1
    scale.value = Math.max(0.1, Math.min(10, scale.value + delta))
  }
  e.preventDefault()
}

function handleDoubleClick() {
  if (clickThrough.value) {
    clickThrough.value = false
  } else {
    emit('minimize')
  }
}

function rotate(deg: number) {
  rotation.value = (rotation.value + deg) % 360
}

function flipHorizontal() {
  scale.value = -scale.value
}

function flipVertical() {
  scale.value = scale.value * -1
}

function toggleClickThrough() {
  clickThrough.value = !clickThrough.value
}

function decreaseOpacity() {
  opacity.value = Math.max(0, opacity.value - 10)
}

function increaseOpacity() {
  opacity.value = Math.min(100, opacity.value + 10)
}

function minimize() {
  emit('minimize')
}

function close() {
  emit('close')
}

function handleKeyDown(e: KeyboardEvent) {
  switch (e.key) {
    case '1':
      rotate(90)
      break
    case '2':
      rotate(-90)
      break
    case '3':
      flipHorizontal()
      break
    case '4':
      flipVertical()
      break
    case 'Escape':
      close()
      break
    case '+':
    case '=':
      scale.value = Math.min(10, scale.value + 0.1)
      break
    case '-':
      scale.value = Math.max(0.1, scale.value - 0.1)
      break
  }
}

onMounted(() => {
  window.addEventListener('keydown', handleKeyDown)
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', handleKeyDown)
})
</script>

<style scoped>
.pin-window {
  position: fixed;
  z-index: 9000;
  cursor: move;
  user-select: none;
  transition: pointer-events 0.2s;
}

.title-bar {
  position: absolute;
  top: -40px;
  left: 50%;
  transform: translateX(-50%);
  background: rgba(30, 30, 30, 0.9);
  border-radius: 8px;
  padding: 4px 8px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.4);
  white-space: nowrap;
  z-index: 1;
}

.title-bar-controls {
  display: flex;
  align-items: center;
  gap: 2px;
}

.control-btn {
  width: 28px;
  height: 28px;
  border: none;
  border-radius: 4px;
  background: transparent;
  color: white;
  cursor: pointer;
  font-size: 14px;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.2s;
}

.control-btn:hover {
  background: rgba(255, 255, 255, 0.1);
}

.control-btn.active {
  background: rgba(64, 156, 255, 0.4);
}

.close-btn:hover {
  background: rgba(255, 50, 50, 0.4);
}

.control-divider {
  width: 1px;
  height: 20px;
  background: rgba(255, 255, 255, 0.2);
  margin: 0 4px;
}

.content-area {
  display: flex;
  align-items: center;
  justify-content: center;
  transition: transform 0.2s;
}

.pin-image {
  max-width: 100%;
  max-height: 100%;
  pointer-events: none;
}

.pin-placeholder {
  padding: 20px;
  background: rgba(0, 0, 0, 0.5);
  border-radius: 8px;
  color: white;
}

.resize-indicator {
  position: absolute;
  bottom: -30px;
  left: 50%;
  transform: translateX(-50%);
  background: rgba(0, 0, 0, 0.8);
  color: white;
  padding: 4px 12px;
  border-radius: 4px;
  font-size: 12px;
  pointer-events: none;
}
</style>
