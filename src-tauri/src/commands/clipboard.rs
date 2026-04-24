use arboard::Clipboard;

#[derive(serde::Serialize)]
pub struct ClipboardResult {
    pub success: bool,
    pub message: String,
}

#[tauri::command]
pub fn copy_text_to_clipboard(text: String) -> Result<ClipboardResult, String> {
    let mut clipboard = Clipboard::new().map_err(|e| format!("Failed to open clipboard: {}", e))?;
    clipboard.set_text(&text).map_err(|e| format!("Failed to set text: {}", e))?;
    
    Ok(ClipboardResult {
        success: true,
        message: "Text copied to clipboard".to_string(),
    })
}

#[tauri::command]
pub fn get_clipboard_text() -> Result<String, String> {
    let mut clipboard = Clipboard::new().map_err(|e| format!("Failed to open clipboard: {}", e))?;
    let text = clipboard.get_text().map_err(|e| format!("Failed to get text: {}", e))?;
    
    Ok(text)
}
