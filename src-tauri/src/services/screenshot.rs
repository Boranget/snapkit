use screenshots::Screen;
use std::fs;
use std::io::Read;
use std::path::PathBuf;
use base64::{Engine as _, engine::general_purpose::STANDARD};

use crate::core::ScreenInfo;
use crate::core::CaptureResult;

pub fn list_screens_internal() -> Result<Vec<ScreenInfo>, String> {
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

pub fn capture_screen_internal() -> Result<CaptureResult, String> {
    let screens = Screen::all().map_err(|e| e.to_string())?;
    let screen = &screens[0];
    
    let image = screen.capture().map_err(|e| e.to_string())?;
    let width = image.width();
    let height = image.height();
    
    let dir = get_screenshot_dir();
    let filename = format!("snapkit_{}.png", chrono::Utc::now().timestamp());
    let path = dir.join(&filename);
    
    image.save(&path).map_err(|e| e.to_string())?;
    
    let mut file = fs::File::open(&path).map_err(|e| e.to_string())?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer).map_err(|e| e.to_string())?;
    let base64_data = STANDARD.encode(&buffer);
    
    Ok(CaptureResult {
        success: true,
        path: Some(path.to_string_lossy().to_string()),
        base64_data: Some(format!("data:image/png;base64,{}", base64_data)),
        error: None,
        width,
        height,
    })
}

pub fn capture_region_internal(x: i32, y: i32, width: u32, height: u32, screen_id: u32) -> Result<CaptureResult, String> {
    let screens = Screen::all().map_err(|e| e.to_string())?;
    let screen = screens.get(screen_id as usize).ok_or("Screen not found")?;
    
    let image = screen.capture_area(x, y, width, height).map_err(|e| e.to_string())?;
    let img_width = image.width();
    let img_height = image.height();
    
    let dir = get_screenshot_dir();
    let filename = format!("snapkit_{}_region.png", chrono::Utc::now().timestamp());
    let path = dir.join(&filename);
    
    image.save(&path).map_err(|e| e.to_string())?;
    
    let mut file = fs::File::open(&path).map_err(|e| e.to_string())?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer).map_err(|e| e.to_string())?;
    let base64_data = STANDARD.encode(&buffer);
    
    Ok(CaptureResult {
        success: true,
        path: Some(path.to_string_lossy().to_string()),
        base64_data: Some(format!("data:image/png;base64,{}", base64_data)),
        error: None,
        width: img_width,
        height: img_height,
    })
}

fn get_screenshot_dir() -> PathBuf {
    let dir = dirs::picture_dir().unwrap_or_else(|| PathBuf::from("."));
    let snapkit_dir = dir.join("SnapKit");
    fs::create_dir_all(&snapkit_dir).ok();
    snapkit_dir
}
