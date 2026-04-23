import { defineStore } from 'pinia'
import { ref } from 'vue'

export interface HistoryItem {
  id: string
  path: string
  timestamp: number
  thumbnail?: string
}

export const useHistoryStore = defineStore('history', () => {
  const items = ref<HistoryItem[]>([])

  function addItem(item: HistoryItem) {
    items.value.unshift(item)
  }

  function removeItem(id: string) {
    items.value = items.value.filter(item => item.id !== id)
  }

  function clearHistory() {
    items.value = []
  }

  return {
    items,
    addItem,
    removeItem,
    clearHistory,
  }
})
