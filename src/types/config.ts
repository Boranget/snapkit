export interface Config {
  general: GeneralConfig
  snip: SnipConfig
  paste: PasteConfig
  annotate: AnnotateConfig
  hotkeys: Record<string, string>
}

export interface GeneralConfig {
  language: string
  start_on_boot: boolean
  check_for_updates: boolean
}

export interface SnipConfig {
  snip_count_max: number
  auto_detect_ui: boolean
  capture_cursor: boolean
  window_lost_focus_cancel: boolean
}

export interface PasteConfig {
  max_restorable: number
  smooth_scale: boolean
  file_path_to_image: boolean
}

export interface AnnotateConfig {
  default_color: string
  default_thickness: number
}
