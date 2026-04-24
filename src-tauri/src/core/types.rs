use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ScreenInfo {
    pub id: u32,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CaptureResult {
    pub success: bool,
    pub path: Option<String>,
    pub base64_data: Option<String>,
    pub error: Option<String>,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone)]
pub struct ScreenshotState {
    pub image_data: Option<Vec<u8>>,
    pub width: u32,
    pub height: u32,
}

impl ScreenshotState {
    pub fn new() -> Self {
        Self {
            image_data: None,
            width: 0,
            height: 0,
        }
    }
}

impl Default for ScreenshotState {
    fn default() -> Self {
        Self::new()
    }
}
