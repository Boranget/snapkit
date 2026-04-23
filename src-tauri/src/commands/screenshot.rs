use tauri::{path::BaseDirectory, AppHandle, Manager};
use screenshots::Screen;

#[tauri::command]
pub fn screenshot(app: AppHandle) -> Result<String, String> {
    eprintln!("[Rust] screenshot 命令被调用");
    let monitors = Screen::all().map_err(|e| e.to_string())?;
    let primary = &monitors[0];
    
    let image = primary.capture().map_err(|e| e.to_string())?;
    
    let file_path = app
        .path()
        .resolve("temp_screenshot.png", BaseDirectory::AppData)
        .map_err(|e| e.to_string())?;
    
    eprintln!("[Rust] 截图文件路径：{:?}", file_path);
    
    // 确保目录存在
    if let Some(parent) = file_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            eprintln!("[Rust] 创建目录失败：{}", e);
            e.to_string()
        })?;
    }
    
    image.save(&file_path).map_err(|e| {
        eprintln!("[Rust] 保存截图失败：{}", e);
        e.to_string()
    })?;
    
    eprintln!("[Rust] 截图成功，返回路径：{:?}", file_path);
    Ok(file_path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn screenshot_crop(
    app: AppHandle,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> Result<String, String> {
    let file_path = app
        .path()
        .resolve("temp_screenshot.png", BaseDirectory::AppData)
        .map_err(|e| e.to_string())?;
    
    let image = image::open(&file_path).map_err(|e| e.to_string())?;
    let cropped = image.crop_imm(x, y, width, height);
    
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs();
    
    let save_dir = app
        .path()
        .resolve("screenshots", BaseDirectory::AppData)
        .map_err(|e| e.to_string())?;
    
    std::fs::create_dir_all(&save_dir).map_err(|e| e.to_string())?;
    
    let save_path = save_dir.join(format!("{}.png", timestamp));
    cropped.save(&save_path).map_err(|e| e.to_string())?;
    
    let _ = std::fs::remove_file(&file_path);
    
    Ok(save_path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn screenshot_copy(app: AppHandle, x: u32, y: u32, width: u32, height: u32) -> Result<String, String> {
    let file_path = app
        .path()
        .resolve("temp_screenshot.png", BaseDirectory::AppData)
        .map_err(|e| e.to_string())?;
    
    let image = image::open(&file_path).map_err(|e| e.to_string())?;
    let cropped = image.crop_imm(x, y, width, height);
    
    let temp_clipboard_path = app
        .path()
        .resolve("temp_clipboard.png", BaseDirectory::AppData)
        .map_err(|e| e.to_string())?;
    
    cropped.save(&temp_clipboard_path).map_err(|e| e.to_string())?;
    
    Ok(temp_clipboard_path.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn open_screenshot_window(app_handle: tauri::AppHandle) -> Result<(), String> {
    use tauri::{WebviewUrl, WebviewWindowBuilder};
    
    eprintln!("[Rust] 打开截图窗口...");
    
    // 检查是否已经存在截图窗口
    if let Some(existing) = app_handle.get_webview_window("screenshot_overlay") {
        eprintln!("[Rust] 截图窗口已存在，将其前置");
        let _ = existing.set_focus();
        return Ok(());
    }
    eprintln!("[Rust] 截图窗口不存在，继续创建");
    
    if let Some(main) = app_handle.get_webview_window("main") {
        eprintln!("[Rust] 找到主窗口，正在隐藏...");
        let _ = main.hide();
        eprintln!("[Rust] 主窗口已隐藏");
    } else {
        eprintln!("[Rust] 警告：未找到主窗口");
    }
    
    eprintln!("[Rust] 开始创建截图窗口...");
    
    // 使用 tauri://localhost URL 确保 Tauri API 正确注入
    let url = WebviewUrl::App("index.html?mode=screenshot".into());
    eprintln!("[Rust] 使用 URL: {:?}", url);
    
    eprintln!("[Rust] 开始创建 WebviewWindowBuilder...");
    let builder = WebviewWindowBuilder::new(
        &app_handle,
        "screenshot_overlay",
        url,
    )
    .title("截图")
    .fullscreen(true)
    .decorations(false)
    .always_on_top(true)
    .focused(true)
    .devtools(true);
    
    eprintln!("[Rust] 调用 build() 创建窗口...");
    match builder.build() {
        Ok(win) => {
            eprintln!("[Rust] 截图窗口创建成功！窗口标签：{}", win.label());
            // 延迟打开开发者工具，确保窗口已完全加载
            #[cfg(debug_assertions)]
            {
                let win_clone = win.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(500));
                    eprintln!("[Rust] 尝试打开开发者工具...");
                    let _ = win_clone.open_devtools();
                    eprintln!("[Rust] 开发者工具已打开");
                });
            }
            eprintln!("[Rust] open_screenshot_window 完成，返回 Ok");
            Ok(())
        }
        Err(e) => {
            eprintln!("[Rust] 创建窗口失败，错误：{}", e);
            Err(format!("创建窗口失败：{}", e))
        }
    }
}

#[tauri::command]
pub fn close_screenshot_window(app_handle: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app_handle.get_webview_window("screenshot_overlay") {
        let _ = window.close();
    }
    
    if let Some(main) = app_handle.get_webview_window("main") {
        let _ = main.show();
        let _ = main.set_focus();
    }
    
    Ok(())
}
