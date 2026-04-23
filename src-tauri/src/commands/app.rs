#[tauri::command]
pub fn greet(name: &str) -> String {
    format!("Hello, {}! Welcome to SnapKit!", name)
}

#[tauri::command]
pub fn get_app_info() -> serde_json::Value {
    serde_json::json!({
        "name": "SnapKit",
        "version": env!("CARGO_PKG_VERSION"),
        "platform": std::env::consts::OS,
        "description": "A cross-platform screenshot and pin tool"
    })
}
