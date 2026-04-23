<template>
  <div v-if="visible" class="annotation-toolbar">
    <div class="tools-section">
      <button
        v-for="tool in tools"
        :key="tool.id"
        class="tool-btn"
        :class="{ active: currentTool === tool.id }"
        @click="selectTool(tool.id)"
        :title="tool.name"
      >
        <span class="tool-icon">{{ tool.icon }}</span>
      </button>
    </div>

    <div class="colors-section">
      <div class="color-picker-wrapper">
        <button class="current-color" :style="{ backgroundColor: color }" @click="showColorDialog = true">
          🎨
        </button>
      </div>
      <div class="color-palette">
        <div
          v-for="c in presetColors"
          :key="c"
          class="color-swatch"
          :style="{ backgroundColor: c }"
          @click="setColor(c)"
        ></div>
      </div>
    </div>

    <div class="actions-section">
      <button class="action-btn" @click="undo" :disabled="!canUndo" title="撤销 (Ctrl+Z)">
        ↩️ 撤销
      </button>
      <button class="action-btn" @click="redo" :disabled="!canRedo" title="重做 (Ctrl+Y)">
        ↪️ 重做
      </button>
      <button class="action-btn" @click="clearAll" title="清除所有标注">
        🗑️ 清除
      </button>
      <div class="action-divider"></div>
      <button class="action-btn primary" @click="$emit('save')" title="保存 (Ctrl+S)">
        💾 保存
      </button>
      <button class="action-btn primary" @click="$emit('pin')" title="贴图 (Ctrl+T)">
        📌 贴图
      </button>
      <button class="action-btn" @click="$emit('close')" title="关闭 (Esc)">
        ✕ 关闭
      </button>
    </div>

    <div v-if="showColorDialog" class="color-dialog" @click.self="showColorDialog = false">
      <div class="color-dialog-content">
        <h3>选择颜色</h3>
        <input type="color" v-model="color" class="color-input" />
        <div class="alpha-control">
          <label>透明度: {{ alpha }}</label>
          <input type="range" v-model="alpha" min="0" max="255" />
        </div>
        <button class="confirm-btn" @click="showColorDialog = false">确定</button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import { useAnnotationStore, type ToolType } from '@/stores/annotation'

const emit = defineEmits<{
  save: []
  pin: []
  close: []
}>()

const annotationStore = useAnnotationStore()
const currentTool = computed(() => annotationStore.currentTool)
const color = computed({
  get: () => annotationStore.toolColor,
  set: (c: string) => annotationStore.setColor(c)
})
const alpha = ref(255)
const visible = ref(true)
const showColorDialog = ref(false)

const tools = [
  { id: 'rect' as ToolType, name: '矩形', icon: '⬜' },
  { id: 'ellipse' as ToolType, name: '椭圆', icon: '⭕' },
  { id: 'line' as ToolType, name: '直线', icon: '➖' },
  { id: 'arrow' as ToolType, name: '箭头', icon: '➡️' },
  { id: 'polyline' as ToolType, name: '折线', icon: '📐' },
  { id: 'pencil' as ToolType, name: '画笔', icon: '✏️' },
  { id: 'marker' as ToolType, name: '马克笔', icon: '🖍️' },
  { id: 'text' as ToolType, name: '文字', icon: '📝' },
  { id: 'number' as ToolType, name: '序号', icon: '🔢' },
  { id: 'mosaic' as ToolType, name: '马赛克', icon: '🔲' },
  { id: 'blur' as ToolType, name: '模糊', icon: '🌫️' },
  { id: 'eraser' as ToolType, name: '橡皮擦', icon: '🧹' },
]

const presetColors = [
  '#FF0000', '#FF6600', '#FFCC00', '#33CC00',
  '#0099FF', '#6633FF', '#CC33FF', '#FF3399',
  '#FFFFFF', '#CCCCCC', '#999999', '#666666',
  '#333333', '#000000', '#00FFFF', '#FF00FF',
]

function selectTool(tool: ToolType) {
  annotationStore.setTool(tool)
}

function setColor(c: string) {
  annotationStore.setColor(c)
}

function undo() {
  console.log('Undo')
}

function redo() {
  console.log('Redo')
}

function clearAll() {
  console.log('Clear all annotations')
}

const canUndo = ref(false)
const canRedo = ref(false)
</script>

<style scoped>
.annotation-toolbar {
  position: fixed;
  top: 20px;
  left: 50%;
  transform: translateX(-50%);
  background: rgba(30, 30, 30, 0.95);
  border-radius: 12px;
  padding: 12px 16px;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.5);
  z-index: 10001;
  display: flex;
  flex-direction: column;
  gap: 12px;
  min-width: 600px;
}

.tools-section {
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
}

.tool-btn {
  width: 40px;
  height: 40px;
  border: none;
  border-radius: 8px;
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
  background: rgba(64, 156, 255, 0.4);
  border: 2px solid #409cff;
}

.tool-icon {
  font-size: 20px;
}

.colors-section {
  display: flex;
  align-items: center;
  gap: 12px;
}

.color-picker-wrapper {
  display: flex;
}

.current-color {
  width: 36px;
  height: 36px;
  border: 2px solid white;
  border-radius: 8px;
  cursor: pointer;
  font-size: 18px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.color-palette {
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
}

.color-swatch {
  width: 20px;
  height: 20px;
  border-radius: 4px;
  cursor: pointer;
  border: 1px solid rgba(255, 255, 255, 0.3);
  transition: transform 0.2s;
}

.color-swatch:hover {
  transform: scale(1.2);
}

.actions-section {
  display: flex;
  gap: 6px;
  align-items: center;
}

.action-btn {
  padding: 8px 16px;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: white;
  cursor: pointer;
  font-size: 13px;
  transition: all 0.2s;
}

.action-btn:hover:not(:disabled) {
  background: rgba(255, 255, 255, 0.1);
}

.action-btn:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

.action-btn.primary {
  background: rgba(64, 156, 255, 0.4);
}

.action-btn.primary:hover {
  background: rgba(64, 156, 255, 0.6);
}

.action-divider {
  width: 1px;
  height: 24px;
  background: rgba(255, 255, 255, 0.2);
}

.color-dialog {
  position: fixed;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  background: rgba(0, 0, 0, 0.7);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 10002;
}

.color-dialog-content {
  background: #2a2a2a;
  padding: 24px;
  border-radius: 12px;
  min-width: 300px;
  text-align: center;
}

.color-dialog-content h3 {
  color: white;
  margin-bottom: 16px;
}

.color-input {
  width: 100%;
  height: 60px;
  border: none;
  border-radius: 8px;
  cursor: pointer;
  margin-bottom: 16px;
}

.alpha-control {
  margin-bottom: 16px;
  color: white;
}

.alpha-control label {
  display: block;
  margin-bottom: 8px;
}

.alpha-control input {
  width: 100%;
}

.confirm-btn {
  padding: 10px 32px;
  border: none;
  border-radius: 8px;
  background: #409cff;
  color: white;
  cursor: pointer;
  font-size: 14px;
}

.confirm-btn:hover {
  background: #5aadff;
}
</style>
