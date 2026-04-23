<template>
  <div class="settings-container">
    <div class="settings-header">
      <h1>⚙️ SnapKit 设置</h1>
    </div>
    <div class="settings-content">
      <div class="settings-group">
        <h2>快捷键设置</h2>
        <div class="setting-item">
          <label>截图快捷键</label>
          <div class="shortcut-display">Alt + F3</div>
        </div>
      </div>
      <div class="settings-group">
        <h2>关于</h2>
        <div class="setting-item">
          <label>版本</label>
          <span>{{ appInfo.version }}</span>
        </div>
        <div class="setting-item">
          <label>平台</label>
          <span>{{ appInfo.platform }}</span>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'

const appInfo = ref({
  name: 'SnapKit',
  version: '0.1.0',
  platform: 'unknown',
  description: '',
})

onMounted(async () => {
  try {
    const info = await invoke('get_app_info')
    appInfo.value = info as typeof appInfo.value
  } catch {
    // ignore
  }
})
</script>

<style scoped>
.settings-container {
  width: 100%;
  height: 100vh;
  background: linear-gradient(135deg, #1a1a2e 0%, #16213e 100%);
  color: white;
  overflow-y: auto;
}

.settings-header {
  padding: 20px 24px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
}

.settings-header h1 {
  margin: 0;
  font-size: 24px;
}

.settings-content {
  padding: 24px;
}

.settings-group {
  margin-bottom: 24px;
}

.settings-group h2 {
  font-size: 16px;
  color: rgba(255, 255, 255, 0.6);
  margin-bottom: 12px;
  text-transform: uppercase;
  letter-spacing: 1px;
}

.setting-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 12px 0;
  border-bottom: 1px solid rgba(255, 255, 255, 0.05);
}

.setting-item label {
  color: rgba(255, 255, 255, 0.8);
}

.shortcut-display {
  background: rgba(255, 255, 255, 0.1);
  padding: 6px 12px;
  border-radius: 6px;
  font-family: monospace;
  font-size: 14px;
}
</style>
