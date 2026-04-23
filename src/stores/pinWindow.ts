import { defineStore } from 'pinia'
import { ref } from 'vue'

export interface PinWindowData {
  id: string
  imageSrc: string | null
  x: number
  y: number
  width: number
  height: number
  groupId: string
}

export const usePinWindowStore = defineStore('pinWindow', () => {
  const windows = ref<PinWindowData[]>([])
  const nextId = ref(1)

  function createWindow(data: Partial<PinWindowData>): string {
    const id = `pin-${nextId.value++}`
    const newWindow: PinWindowData = {
      id,
      imageSrc: data.imageSrc ?? null,
      x: data.x ?? 100,
      y: data.y ?? 100,
      width: data.width ?? 300,
      height: data.height ?? 200,
      groupId: data.groupId ?? 'default',
    }
    windows.value.push(newWindow)
    return id
  }

  function removeWindow(id: string) {
    windows.value = windows.value.filter(w => w.id !== id)
  }

  function updateWindow(id: string, data: Partial<PinWindowData>) {
    const window = windows.value.find(w => w.id === id)
    if (window) {
      Object.assign(window, data)
    }
  }

  function clearAll() {
    windows.value = []
  }

  return {
    windows,
    createWindow,
    removeWindow,
    updateWindow,
    clearAll,
  }
})
