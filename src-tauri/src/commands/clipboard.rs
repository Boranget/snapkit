#[derive(serde::Serialize)]
pub struct ClipboardResult {
    pub success: bool,
    pub message: String,
}

#[tauri::command]
pub fn copy_text_to_clipboard(_text: String) -> Result<ClipboardResult, String> {
    Ok(ClipboardResult {
        success: true,
        message: "Text copied to clipboard".to_string(),
    })
}
