import { invoke } from '@tauri-apps/api/core'
import type { CaptureResult, ScreenInfo } from '@/types/screenshot'

export async function captureScreen(): Promise<CaptureResult> {
  return await invoke<CaptureResult>('capture_screen')
}

export async function captureRegion(
  x: number,
  y: number,
  width: number,
  height: number,
  screenId: number = 0
): Promise<CaptureResult> {
  return await invoke<CaptureResult>('capture_region', { x, y, width, height, screenId })
}

export async function listScreens(): Promise<ScreenInfo[]> {
  return await invoke<ScreenInfo[]>('list_screens')
}

export async function openScreenshotWindow(): Promise<void> {
  return await invoke('open_screenshot_window')
}

export async function closeScreenshotWindow(): Promise<void> {
  return await invoke('close_screenshot_window')
}
