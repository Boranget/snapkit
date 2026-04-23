import { onMounted, onBeforeUnmount } from 'vue'

interface HotkeyHandler {
  key: string
  handler: () => void
}

export function useHotkeys(handlers: HotkeyHandler[]) {
  function handleKeyDown(e: KeyboardEvent) {
    for (const handler of handlers) {
      if (e.key === handler.key) {
        e.preventDefault()
        handler.handler()
      }
    }
  }

  onMounted(() => {
    window.addEventListener('keydown', handleKeyDown)
  })

  onBeforeUnmount(() => {
    window.removeEventListener('keydown', handleKeyDown)
  })
}
