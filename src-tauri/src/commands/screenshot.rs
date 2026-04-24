use tauri::{path::BaseDirectory, AppHandle, Manager};
use screenshots::Screen;
use arboard::{Clipboard, ImageData};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use std::io::Read;
use crate::core::{ScreenInfo, CaptureResult};

#[tauri::command]
pub fn list_screens() -> Result<Vec<ScreenInfo>, String> {
    eprintln!("[Rust] list_screens 命令被调用");
    let screens = Screen::all().map_err(|e| e.to_string())?;
    let mut result = Vec::new();
    
    for (i, screen) in screens.iter().enumerate() {
        result.push(ScreenInfo {
            id: i as u32,
            name: format!("Screen {}", i + 1),
            width: screen.display_info.width,
            height: screen.display_info.height,
            x: screen.display_info.x,
            y: screen.display_info.y,
        });
    }
    
    Ok(result)
}

#[tauri::command]
pub fn capture_region(app: AppHandle, x: i32, y: i32, width: u32, height: u32, screen_id: u32) -> Result<CaptureResult, String> {
    eprintln!("[Rust] capture_region 命令被调用: ({}, {}, {}x{})", x, y, width, height);
    
    let screens = Screen::all().map_err(|e| e.to_string())?;
    let screen = screens.get(screen_id as usize).ok_or("Screen not found")?;
    
    let image = screen.capture_area(x, y, width, height).map_err(|e| e.to_string())?;
    let img_width = image.width();
    let img_height = image.height();
    
    let file_path = app
        .path()
        .resolve("temp_screenshot.png", BaseDirectory::AppData)
        .map_err(|e| e.to_string())?;
    
    if let Some(parent) = file_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    
    image.save(&file_path).map_err(|e| e.to_string())?;
    
    let mut file = std::fs::File::open(&file_path).map_err(|e| e.to_string())?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer).map_err(|e| e.to_string())?;
    let base64_data = STANDARD.encode(&buffer);
    
    eprintln!("[Rust] 区域截图完成，已保存到: {:?}", file_path);
    
    Ok(CaptureResult {
        success: true,
        path: Some(file_path.to_string_lossy().to_string()),
        base64_data: Some(format!("data:image/png;base64,{}", base64_data)),
        error: None,
        width: img_width,
        height: img_height,
    })
}

#[tauri::command]
pub fn capture_screen(app: AppHandle) -> Result<CaptureResult, String> {
    eprintln!("[Rust] capture_screen 命令被调用");
    
    let mut screenshot_window_hidden = false;
    if let Some(screenshot_win) = app.get_webview_window("screenshot_overlay") {
        eprintln!("[Rust] 隐藏截图窗口");
        if screenshot_win.hide().is_ok() {
            screenshot_window_hidden = true;
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
    
    let monitors = Screen::all().map_err(|e| e.to_string())?;
    let primary = &monitors[0];
    
    eprintln!("[Rust] 开始截图...");
    let image = primary.capture().map_err(|e| e.to_string())?;
    eprintln!("[Rust] 截图完成，图片尺寸：{}x{}", image.width(), image.height());
    
    let file_path = app
        .path()
        .resolve("temp_screenshot.png", BaseDirectory::AppData)
        .map_err(|e| e.to_string())?;
    
    eprintln!("[Rust] 截图文件路径：{:?}", file_path);
    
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
    
    let path = file_path.to_string_lossy().to_string();
    let img_width = image.width();
    let img_height = image.height();
    
    let mut file = std::fs::File::open(&file_path).map_err(|e| e.to_string())?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer).map_err(|e| e.to_string())?;
    let base64_data = STANDARD.encode(&buffer);
    
    eprintln!("[Rust] 截图成功，base64 数据长度：{}", base64_data.len());
    
    if screenshot_window_hidden {
        if let Some(screenshot_win) = app.get_webview_window("screenshot_overlay") {
            eprintln!("[Rust] 重新显示截图窗口");
            let _ = screenshot_win.show();
        }
    }
    
    Ok(CaptureResult {
        success: true,
        path: Some(path),
        base64_data: Some(format!("data:image/png;base64,{}", base64_data)),
        error: None,
        width: img_width,
        height: img_height,
    })
}

#[tauri::command]
pub fn screenshot_and_copy(app: AppHandle) -> Result<(), String> {
    eprintln!("[Rust] screenshot_and_copy 命令被调用");
    
    let monitors = Screen::all().map_err(|e| e.to_string())?;
    let primary = &monitors[0];
    
    eprintln!("[Rust] 开始截图...");
    let image = primary.capture().map_err(|e| e.to_string())?;
    eprintln!("[Rust] 截图完成，图片尺寸：{}x{}", image.width(), image.height());
    
    let temp_path = app
        .path()
        .resolve("temp_screenshot.png", BaseDirectory::AppData)
        .map_err(|e| e.to_string())?;
    
    if let Some(parent) = temp_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    
    image.save(&temp_path).map_err(|e| {
        eprintln!("[Rust] 保存截图失败：{}", e);
        e.to_string()
    })?;
    
    eprintln!("[Rust] 截图已保存到: {:?}", temp_path);
    
    let image_data = image::open(&temp_path).map_err(|e| e.to_string())?;
    let rgba = image_data.to_rgba8();
    let (width, height) = rgba.dimensions();
    
    let img_data = ImageData {
        width: width as usize,
        height: height as usize,
        bytes: std::borrow::Cow::Owned(rgba.to_vec()),
    };
    
    let mut clipboard = Clipboard::new().map_err(|e| e.to_string())?;
    clipboard.set_image(img_data).map_err(|e| e.to_string())?;
    
    let _ = std::fs::remove_file(&temp_path);
    
    eprintln!("[Rust] 截图已复制到剪贴板");
    Ok(())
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
pub fn screenshot_copy(app: AppHandle, x: u32, y: u32, width: u32, height: u32) -> Result<(), String> {
    let file_path = app
        .path()
        .resolve("temp_screenshot.png", BaseDirectory::AppData)
        .map_err(|e| e.to_string())?;
    
    let image = image::open(&file_path).map_err(|e| e.to_string())?;
    let cropped = image.crop_imm(x, y, width, height);
    let rgba = cropped.to_rgba8();
    
    let img_data = arboard::ImageData {
        width: width as usize,
        height: height as usize,
        bytes: std::borrow::Cow::Owned(rgba.to_vec()),
    };
    
    let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    clipboard.set_image(img_data).map_err(|e| e.to_string())?;
    
    eprintln!("[Rust] 框选区域已复制到剪贴板");
    Ok(())
}

#[tauri::command]
pub fn capture_region_and_copy(
    app: AppHandle,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    screen_id: u32
) -> Result<(), String> {
    eprintln!("=============================");
    eprintln!("[Rust] ===== capture_region_and_copy 命令被调用 =====");
    eprintln!("[Rust] 参数：x={}, y={}, width={}, height={}, screen_id={}", x, y, width, height, screen_id);
    
    let mut screenshot_window_hidden = false;
    if let Some(screenshot_win) = app.get_webview_window("screenshot_overlay") {
        eprintln!("[Rust] 找到截图窗口，尝试隐藏...");
        if screenshot_win.hide().is_ok() {
            screenshot_window_hidden = true;
            eprintln!("[Rust] 截图窗口已隐藏");
            std::thread::sleep(std::time::Duration::from_millis(100));
        } else {
            eprintln!("[Rust] 隐藏截图窗口失败");
        }
    } else {
        eprintln!("[Rust] 未找到截图窗口");
    }
    
    eprintln!("[Rust] 获取屏幕列表...");
    let screens = Screen::all().map_err(|e| {
        eprintln!("[Rust] 获取屏幕列表失败：{}", e);
        e.to_string()
    })?;
    eprintln!("[Rust] 找到 {} 个屏幕", screens.len());
    
    let screen = screens.get(screen_id as usize).ok_or_else(|| {
        eprintln!("[Rust] 屏幕 ID {} 不存在", screen_id);
        "Screen not found"
    })?;
    eprintln!("[Rust] 选中屏幕：{:?}", screen.display_info);
    
    eprintln!("[Rust] 开始捕获区域 ({}, {}, {}x{})...", x, y, width, height);
    let image = screen.capture_area(x, y, width, height).map_err(|e| {
        eprintln!("[Rust] 捕获区域失败：{}", e);
        e.to_string()
    })?;
    eprintln!("[Rust] ✓ 区域截图完成，尺寸：{}x{}", image.width(), image.height());
    
    eprintln!("[Rust] 转换图片数据为 RGBA 格式...");
    let img_data = ImageData {
        width: width as usize,
        height: height as usize,
        bytes: std::borrow::Cow::Owned(image.to_vec()),
    };
    eprintln!("[Rust] 图片数据大小：{} bytes", img_data.bytes.len());
    
    eprintln!("[Rust] 打开剪贴板...");
    let mut clipboard = Clipboard::new().map_err(|e| {
        eprintln!("[Rust] 打开剪贴板失败：{}", e);
        e.to_string()
    })?;
    eprintln!("[Rust] ✓ 剪贴板已打开");
    
    eprintln!("[Rust] 设置剪贴板图片...");
    clipboard.set_image(img_data).map_err(|e| {
        eprintln!("[Rust] 设置剪贴板图片失败：{}", e);
        e.to_string()
    })?;
    eprintln!("[Rust] ✓ 图片已成功复制到剪贴板");
    
    if screenshot_window_hidden {
        if let Some(screenshot_win) = app.get_webview_window("screenshot_overlay") {
            eprintln!("[Rust] 重新显示截图窗口...");
            let _ = screenshot_win.show();
            eprintln!("[Rust] ✓ 截图窗口已重新显示");
        }
    }
    
    eprintln!("[Rust] ===== capture_region_and_copy 完成 =====");
    eprintln!("=============================");
    
    Ok(())
}

#[tauri::command]
pub fn open_screenshot_window(app_handle: tauri::AppHandle, copy_mode: bool) -> Result<(), String> {
    use tauri::{WebviewUrl, WebviewWindowBuilder};
    
    eprintln!("[Rust] 打开截图窗口... (copy_mode={})", copy_mode);
    
    if let Some(existing) = app_handle.get_webview_window("screenshot_overlay") {
        eprintln!("[Rust] 截图窗口已存在，将其前置");
        let _ = existing.set_focus();
        return Ok(());
    }
    
    let mode_param = if copy_mode { "screenshot&copy=1" } else { "screenshot" };
    let url = WebviewUrl::App(format!("index.html?mode={}", mode_param).into());
    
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
    
    match builder.build() {
        Ok(win) => {
            eprintln!("[Rust] 截图窗口创建成功！窗口标签：{}", win.label());
            #[cfg(debug_assertions)]
            {
                let win_clone = win.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(500));
                    let _ = win_clone.open_devtools();
                });
            }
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
    
    Ok(())
}

#[tauri::command]
pub fn capture_screen_and_open_window(app_handle: tauri::AppHandle) -> Result<(), String> {
    eprintln!("[Rust] capture_screen_and_open_window 被调用");
    
    if let Some(existing) = app_handle.get_webview_window("screenshot_overlay") {
        eprintln!("[Rust] 检测到已有截图窗口，先销毁");
        let _ = existing.close();
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    
    let monitors = Screen::all().map_err(|e| e.to_string())?;
    let primary = &monitors[0];
    
    eprintln!("[Rust] 开始全屏截图...");
    let image = primary.capture().map_err(|e| e.to_string())?;
    eprintln!("[Rust] 截图完成，图片尺寸：{}x{}", image.width(), image.height());
    
    let file_path = app_handle
        .path()
        .resolve("temp_screenshot.png", BaseDirectory::AppData)
        .map_err(|e| e.to_string())?;
    
    if let Some(parent) = file_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    
    image.save(&file_path).map_err(|e| {
        eprintln!("[Rust] 保存截图失败：{}", e);
        e.to_string()
    })?;
    
    eprintln!("[Rust] 截图已保存到: {:?}", file_path);
    
    open_screenshot_window(app_handle.clone(), false)?;
    
    eprintln!("[Rust] 截图窗口已打开");
    Ok(())
}
