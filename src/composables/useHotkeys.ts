import { onMounted, onBeforeUnmount } from 'vue'

interface HotkeyHandler {
  key: string
  alt?: boolean
  ctrl?: boolean
  shift?: boolean
  handler: () => void
}

export function useHotkeys(handlers: HotkeyHandler[]) {
  function handleKeyDown(e: KeyboardEvent) {
    for (const handler of handlers) {
      if (
        e.key.toLowerCase() === handler.key.toLowerCase() &&
        e.altKey === (handler.alt || false) &&
        e.ctrlKey === (handler.ctrl || false) &&
        e.shiftKey === (handler.shift || false)
      ) {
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
