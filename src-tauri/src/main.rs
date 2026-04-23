#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use snapkit_lib::commands::screenshot;
use snapkit_lib::commands::clipboard;
use snapkit_lib::commands::app;
use snapkit_lib::services::config;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            screenshot::screenshot,
            screenshot::screenshot_crop,
            screenshot::screenshot_copy,
            screenshot::open_screenshot_window,
            screenshot::close_screenshot_window,
            clipboard::copy_text_to_clipboard,
            app::greet,
            app::get_app_info,
            config::load_config,
            config::save_config,
        ])
        .setup(|_app| {
            println!("SnapKit initialized");
            let _config = config::load_config();
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running SnapKit");
}
