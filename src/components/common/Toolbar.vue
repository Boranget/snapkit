<template>
  <div class="toolbar">
    <div class="toolbar-group">
      <button
        v-for="tool in tools"
        :key="tool.id"
        class="tool-btn"
        :class="{ active: annotationStore.currentTool === tool.id }"
        @click="annotationStore.setTool(tool.id as ToolType)"
        :title="tool.name"
      >
        <span class="tool-icon">{{ tool.icon }}</span>
      </button>
    </div>
    <div class="toolbar-divider"></div>
    <div class="toolbar-group">
      <input
        type="color"
        :value="annotationStore.toolColor"
        @input="annotationStore.setColor(($event.target as HTMLInputElement).value)"
        class="color-picker"
        title="颜色"
      />
      <input
        type="range"
        :value="annotationStore.toolSize"
        @input="annotationStore.setSize(Number(($event.target as HTMLInputElement).value))"
        min="1"
        max="20"
        class="size-slider"
        title="大小"
      />
    </div>
    <div class="toolbar-divider"></div>
    <div class="toolbar-group">
      <button class="action-btn primary" @click="$emit('save')" title="保存">
        💾
      </button>
      <button class="action-btn" @click="$emit('copy')" title="复制到剪贴板">
        📋
      </button>
      <button class="action-btn" @click="$emit('pin')" title="贴图">
        📌
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useAnnotationStore, type ToolType } from '@/stores/annotation'

const annotationStore = useAnnotationStore()

const tools = [
  { id: 'select', name: '选择', icon: '🔍' },
  { id: 'arrow', name: '箭头', icon: '➡️' },
  { id: 'rect', name: '矩形', icon: '⬜' },
  { id: 'circle', name: '圆形', icon: '⭕' },
  { id: 'text', name: '文字', icon: '📝' },
  { id: 'mosaic', name: '马赛克', icon: '🔲' },
  { id: 'eraser', name: '橡皮擦', icon: '🧹' },
]

defineEmits<{
  save: []
  copy: []
  pin: []
}>()
</script>

<style scoped>
.toolbar {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 16px;
  background: rgba(30, 30, 30, 0.9);
  border-radius: 8px;
  box-shadow: 0 2px 12px rgba(0, 0, 0, 0.3);
}

.toolbar-group {
  display: flex;
  gap: 4px;
}

.toolbar-divider {
  width: 1px;
  height: 24px;
  background: rgba(255, 255, 255, 0.2);
}

.tool-btn {
  width: 36px;
  height: 36px;
  border: none;
  border-radius: 6px;
  background: transparent;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.2s;
}

.tool-btn:hover {
  background: rgba(255, 255, 255, 0.1);
}

.tool-btn.active {
  background: rgba(64, 156, 255, 0.3);
  border: 1px solid rgba(64, 156, 255, 0.5);
}

.tool-icon {
  font-size: 18px;
}

.color-picker {
  width: 32px;
  height: 32px;
  border: none;
  border-radius: 6px;
  cursor: pointer;
  background: transparent;
}

.size-slider {
  width: 80px;
  cursor: pointer;
}

.action-btn {
  width: 36px;
  height: 36px;
  border: none;
  border-radius: 6px;
  background: transparent;
  cursor: pointer;
  font-size: 18px;
  transition: all 0.2s;
}

.action-btn:hover {
  background: rgba(255, 255, 255, 0.1);
}

.action-btn.primary {
  background: rgba(64, 156, 255, 0.5);
}

.action-btn.primary:hover {
  background: rgba(64, 156, 255, 0.7);
}
</style>
