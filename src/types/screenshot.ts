export interface CaptureResult {
  success: boolean
  path: string | null
  base64_data: string | null
  error: string | null
  width: number
  height: number
}

export interface ScreenInfo {
  id: number
  name: string
  width: number
  height: number
  x: number
  y: number
}
