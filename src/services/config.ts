import { invoke } from '@tauri-apps/api/core'
import type { Config } from '@/types/config'

export async function loadConfig(): Promise<Config> {
  return await invoke<Config>('load_config')
}

export async function saveConfig(config: Config): Promise<void> {
  return await invoke('save_config', { config })
}
