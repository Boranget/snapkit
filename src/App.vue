<template>
  <div id="app-container">
    <template v-if="isScreenshotMode">
      <ScreenshotPage @close="handleScreenshotClose" />
    </template>
    <template v-else>
      <Home />
    </template>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import Home from '@/views/Home.vue'
import ScreenshotPage from '@/views/ScreenshotPage.vue'
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow'

const isScreenshotMode = ref(false)

const detectScreenshotMode = async () => {
  console.log('[App] 开始检测截图模式...')
  const urlParams = new URLSearchParams(window.location.search)
  console.log('[App] URL 参数:', urlParams.toString())
  if (urlParams.get('mode') === 'screenshot') {
    console.log('[App] 通过 URL 参数检测到截图模式')
    isScreenshotMode.value = true
    return
  }
  
  const webviewWindow = getCurrentWebviewWindow()
  const label = await webviewWindow.label
  console.log('[App] 窗口标签:', label)
  if (label === 'screenshot_overlay') {
    console.log('[App] 通过窗口标签检测到截图模式')
    isScreenshotMode.value = true
    return
  }
  
  console.log('[App] 检测到主应用模式')
  isScreenshotMode.value = false
}

function handleScreenshotClose() {
  invoke('close_screenshot_window').catch(console.error)
}

onMounted(() => {
  detectScreenshotMode()
})
</script>

<style scoped>
#app-container {
  width: 100%;
  height: 100vh;
  overflow: hidden;
}
</style>
