<template>
  <div id="app-container">
    <template v-if="isScreenshotMode">
      <ScreenshotPage @close="handleScreenshotClose" />
    </template>
    <template v-else-if="isSettingsMode">
      <Settings />
    </template>
    <template v-else>
      <Home />
    </template>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import Home from '@/views/Home.vue'
import Settings from '@/views/Settings.vue'
import ScreenshotPage from '@/views/ScreenshotPage.vue'
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow'

const isScreenshotMode = ref(false)
const isSettingsMode = ref(false)

const detectMode = async () => {
  const urlParams = new URLSearchParams(window.location.search)
  
  if (urlParams.get('mode') === 'screenshot' || urlParams.get('mode') === 'screenshot&copy=1') {
    isScreenshotMode.value = true
    return
  }
  
  if (urlParams.get('mode') === 'settings') {
    isSettingsMode.value = true
    return
  }
  
  const webviewWindow = getCurrentWebviewWindow()
  const label = await webviewWindow.label
  
  if (label === 'screenshot_overlay') {
    isScreenshotMode.value = true
    return
  }
  
  if (label === 'settings') {
    isSettingsMode.value = true
    return
  }
}

function handleScreenshotClose() {
  invoke('close_screenshot_window').catch(console.error)
}

onMounted(() => {
  detectMode()
})
</script>

<style scoped>
#app-container {
  width: 100%;
  height: 100vh;
  overflow: hidden;
}
</style>
