import { defineStore } from 'pinia'
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { CaptureResult, ScreenInfo } from '@/types/screenshot'

export const useScreenshotStore = defineStore('screenshot', () => {
  const isCapturing = ref(false)
  const currentImage = ref<string | null>(null)
  const lastCaptureResult = ref<CaptureResult | null>(null)

  async function captureScreen(): Promise<CaptureResult | null> {
    try {
      const result = await invoke<CaptureResult>('capture_screen')
      if (result.success) {
        currentImage.value = result.path
        lastCaptureResult.value = result
      }
      return result
    } catch (error) {
      console.error('Screenshot failed:', error)
      return null
    }
  }

  async function captureRegion(x: number, y: number, width: number, height: number): Promise<CaptureResult | null> {
    try {
      const result = await invoke<CaptureResult>('capture_region', { x, y, width, height, screenId: 0 })
      if (result.success) {
        currentImage.value = result.path
        lastCaptureResult.value = result
      }
      return result
    } catch (error) {
      console.error('Region capture failed:', error)
      return null
    }
  }

  async function listScreens(): Promise<ScreenInfo[]> {
    try {
      return await invoke<ScreenInfo[]>('list_screens')
    } catch (error) {
      console.error('List screens failed:', error)
      return []
    }
  }

  function setCapturing(value: boolean) {
    isCapturing.value = value
  }

  function clearSelection() {
    lastCaptureResult.value = null
  }

  function clearCurrentImage() {
    currentImage.value = null
    lastCaptureResult.value = null
  }

  return {
    isCapturing,
    currentImage,
    lastCaptureResult,
    captureScreen,
    captureRegion,
    listScreens,
    setCapturing,
    clearSelection,
    clearCurrentImage,
  }
})
