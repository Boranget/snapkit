use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub hotkey_capture: String,
    pub hotkey_pin: String,
    pub save_path: Option<String>,
    pub show_magnifier: bool,
    pub show_crosshair: bool,
    pub enable_history: bool,
    pub max_history_count: u32,
    pub image_format: String,
    pub image_quality: u32,
}

pub fn default_config() -> Config {
    Config {
        hotkey_capture: "Alt+F3".to_string(),
        hotkey_pin: "Alt+F4".to_string(),
        save_path: None,
        show_magnifier: true,
        show_crosshair: true,
        enable_history: true,
        max_history_count: 100,
        image_format: "png".to_string(),
        image_quality: 95,
    }
}

#[tauri::command]
pub fn load_config() -> Result<Config, String> {
    let config_path = get_config_path();
    
    if config_path.exists() {
        let config_str = fs::read_to_string(&config_path)
            .map_err(|e| format!("Failed to read config: {}", e))?;
        
        let config: Config = serde_json::from_str(&config_str)
            .map_err(|e| format!("Failed to parse config: {}", e))?;
        
        Ok(config)
    } else {
        let config = default_config();
        save_config_internal(&config)?;
        Ok(config)
    }
}

#[tauri::command]
pub fn save_config(config: Config) -> Result<(), String> {
    save_config_internal(&config)
}

fn save_config_internal(config: &Config) -> Result<(), String> {
    let config_path = get_config_path();
    let config_dir = config_path.parent().ok_or("Invalid config path")?;
    
    fs::create_dir_all(config_dir)
        .map_err(|e| format!("Failed to create config directory: {}", e))?;
    
    let config_str = serde_json::to_string_pretty(config)
        .map_err(|e| format!("Failed to serialize config: {}", e))?;
    
    fs::write(&config_path, config_str)
        .map_err(|e| format!("Failed to write config: {}", e))?;
    
    Ok(())
}

fn get_config_path() -> PathBuf {
    let app_dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("SnapKit");
    
    app_dir.join("config.json")
}
