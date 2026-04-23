#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use snapkit_lib::commands::app;
use snapkit_lib::commands::clipboard;
use snapkit_lib::commands::screenshot;
use snapkit_lib::services::config;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Emitter, Manager,
};

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                // 只有设置窗口才隐藏到托盘,其他窗口正常关闭
                if window.label() == "main" {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .setup(|app| {
            println!("SnapKit initialized");
            let _config = config::load_config();

            // 创建托盘菜单
            let settings_i = MenuItem::with_id(app, "settings", "设置", true, None::<String>)?;
            let quit_i = MenuItem::with_id(app, "quit", "退出", true, None::<String>)?;
            let menu = Menu::with_items(app, &[&settings_i, &quit_i])?;

            // 加载托盘图标
            let icon = app
                .default_window_icon()
                .cloned()
                .ok_or("Failed to get window icon")?;

            // 创建系统托盘
            let _tray = TrayIconBuilder::new()
                .icon(icon)
                .menu(&menu)
                .show_menu_on_left_click(false)
                .tooltip("SnapKit")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "settings" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            // 发送应用初始化完成事件
            app.emit("app-ready", ()).ok();

            Ok(())
        })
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
        .run(tauri::generate_context!())
        .expect("error while running SnapKit");
}
