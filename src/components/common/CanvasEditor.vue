<template>
  <div class="canvas-container" ref="containerRef">
    <v-stage
      ref="stageRef"
      :config="stageConfig"
      @mousedown="handleMouseDown"
      @mousemove="handleMouseMove"
      @mouseup="handleMouseUp"
    >
      <v-layer>
        <v-image v-if="image" :config="imageConfig" />
      </v-layer>
      <v-layer>
        <template v-for="shape in shapes" :key="shape.id">
          <v-arrow v-if="shape.type === 'arrow'" :config="shape.config" />
          <v-rect v-else-if="shape.type === 'rect'" :config="shape.config" />
          <v-circle v-else-if="shape.type === 'circle'" :config="shape.config" />
        </template>
        <v-arrow v-if="isDrawing && currentShape" :config="currentShape" />
      </v-layer>
    </v-stage>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import { useAnnotationStore } from '@/stores/annotation'

const annotationStore = useAnnotationStore()

const containerRef = ref<HTMLElement | null>(null)
const stageRef = ref<any>(null)
const image = ref<HTMLImageElement | null>(null)
const isDrawing = ref(false)
const startPoint = ref({ x: 0, y: 0 })
const shapes = ref<any[]>([])

const stageConfig = computed(() => ({
  width: 800,
  height: 600,
}))

const imageConfig = computed(() => ({
  image: image.value,
  x: 0,
  y: 0,
  width: 800,
  height: 600,
}))

const currentShape = ref<any>(null)

function loadScreenshot(src: string) {
  const img = new Image()
  img.src = src
  img.onload = () => {
    image.value = img
  }
}

function handleMouseDown(e: any) {
  if (annotationStore.currentTool === 'select') return
  isDrawing.value = true
  const pos = e.target.getStage().getPointerPosition()
  startPoint.value = pos
  currentShape.value = {
    points: [pos.x, pos.y, pos.x, pos.y],
    stroke: annotationStore.toolColor,
    strokeWidth: annotationStore.toolSize,
  }
}

function handleMouseMove(e: any) {
  if (!isDrawing.value || !currentShape.value) return
  const pos = e.target.getStage().getPointerPosition()
  currentShape.value.points = [startPoint.value.x, startPoint.value.y, pos.x, pos.y]
}

function handleMouseUp() {
  if (!isDrawing.value || !currentShape.value) return
  isDrawing.value = false
  shapes.value.push({
    id: Date.now().toString(),
    type: annotationStore.currentTool,
    config: { ...currentShape.value },
  })
  currentShape.value = null
}

defineExpose({ loadScreenshot })
</script>

<style scoped>
.canvas-container {
  width: 100%;
  height: 100%;
  background: rgba(0, 0, 0, 0.8);
}
</style>
