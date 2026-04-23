import { defineStore } from 'pinia'
import { ref } from 'vue'

export type ToolType = 'select' | 'arrow' | 'rect' | 'circle' | 'text' | 'mosaic' | 'eraser'

export interface AnnotationState {
  currentTool: ToolType
  toolColor: string
  toolSize: number
}

export const useAnnotationStore = defineStore('annotation', () => {
  const currentTool = ref<ToolType>('select')
  const toolColor = ref('#FF0000')
  const toolSize = ref(3)

  function setTool(tool: ToolType) {
    currentTool.value = tool
  }

  function setColor(color: string) {
    toolColor.value = color
  }

  function setSize(size: number) {
    toolSize.value = size
  }

  return {
    currentTool,
    toolColor,
    toolSize,
    setTool,
    setColor,
    setSize,
  }
})
