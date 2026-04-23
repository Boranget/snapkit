<template>
  <div class="home-container">
    <PinWindow
      v-for="pin in pinWindows.windows"
      :key="pin.id"
      :image-src="pin.imageSrc"
      :x="pin.x"
      :y="pin.y"
      @close="pinWindows.removeWindow(pin.id)"
      @minimize="pinWindows.updateWindow(pin.id, { x: 50, y: 50 })"
    />

    <div class="empty-state" v-if="!screenshot.currentImage && pinWindows.windows.length === 0">
      <div class="empty-content">
        <div class="empty-icon">📸</div>
        <h1>SnapKit</h1>
        <p>点击按钮或按 Alt+F3 开始截图</p>
        <button class="capture-btn" @click="handleCapture">
          📷 截取屏幕
        </button>
        <p class="shortcut-hint">快捷键: Alt+F3 截图 | F3 贴图</p>
      </div>
    </div>

    <div class="editor-view" v-if="screenshot.currentImage">
      <AnnotationToolbar
        v-if="showAnnotation"
        @save="handleSave"
        @pin="handlePin"
        @close="showAnnotation = false"
      />
      <CanvasEditor ref="editorRef" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useScreenshotStore } from '@/stores/screenshot'
import { usePinWindowStore } from '@/stores/pinWindow'
import { CanvasEditor } from '@/components/common'
import { AnnotationToolbar } from '@/components/annotation'
import { PinWindow } from '@/components/pin'
import { useHotkeys } from '@/composables/useHotkeys'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'

const screenshot = useScreenshotStore()
const pinWindows = usePinWindowStore()
const editorRef = ref<InstanceType<typeof CanvasEditor> | null>(null)
const showAnnotation = ref(false)

async function handleCapture() {
  await invoke('open_screenshot_window', { copyMode: false })
}

async function handleSave() {
  console.log('Save screenshot')
}

async function handlePin() {
  if (screenshot.currentImage) {
    pinWindows.createWindow({
      imageSrc: screenshot.currentImage,
      x: window.innerWidth / 2 - 200,
      y: window.innerHeight / 2 - 150,
    })
  }
  showAnnotation.value = false
}

useHotkeys([
  { key: 'F3', alt: true, handler: () => handleCapture() },
  { key: 'F3', handler: () => handlePin() },
])

onMounted(async () => {
  await listen('global-shortcut-screenshot', async () => {
    await handleCapture()
  })
})
</script>

<style scoped>
.home-container {
  width: 100%;
  height: 100%;
}

.empty-state {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  background: linear-gradient(135deg, #1a1a2e 0%, #16213e 100%);
}

.empty-content {
  text-align: center;
  color: white;
}

.empty-icon {
  font-size: 80px;
  margin-bottom: 20px;
}

.empty-content h1 {
  font-size: 36px;
  margin-bottom: 12px;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
}

.empty-content p {
  font-size: 16px;
  color: rgba(255, 255, 255, 0.6);
  margin-bottom: 30px;
}

.shortcut-hint {
  font-size: 14px !important;
  color: rgba(255, 255, 255, 0.4) !important;
  margin-top: -15px !important;
}

.capture-btn {
  padding: 14px 32px;
  font-size: 18px;
  border: none;
  border-radius: 12px;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  color: white;
  cursor: pointer;
  transition: transform 0.2s, box-shadow 0.2s;
}

.capture-btn:hover {
  transform: translateY(-2px);
  box-shadow: 0 8px 25px rgba(102, 126, 234, 0.4);
}

.editor-view {
  width: 100%;
  height: 100%;
}
</style>
