#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use snapkit_lib::commands::app;
use snapkit_lib::commands::clipboard;
use snapkit_lib::commands::screenshot;
use snapkit_lib::services::config;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, Code, Modifiers, ShortcutState};

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .on_window_event(|window, event| {
            match event {
                tauri::WindowEvent::CloseRequested { api, .. } => {
                    let label = window.label();
                    eprintln!("[Rust] 窗口关闭请求: {}", label);
                    
                    // 对于设置窗口，隐藏而不是关闭
                    if label == "settings" {
                        api.prevent_close();
                        let _ = window.hide();
                        eprintln!("[Rust] 设置窗口已隐藏");
                    } else {
                        // 其他窗口允许关闭，但应用不会退出
                        // Tauri 2 中需要有托盘图标才能保持运行
                        eprintln!("[Rust] 允许窗口 {} 关闭", label);
                    }
                }
                tauri::WindowEvent::Destroyed => {
                    eprintln!("[Rust] 窗口已销毁: {}", window.label());
                }
                _ => {}
            }
        })
        .setup(|app| {
            println!("SnapKit initialized");
            let _config = config::load_config();

            let screenshot_shortcut = Shortcut::new(Some(Modifiers::ALT), Code::F3);

            let app_handle = app.handle().clone();
            let settings_i = MenuItem::with_id(app, "settings", "设置", true, None::<String>)?;
            let quit_i = MenuItem::with_id(app, "quit", "退出", true, None::<String>)?;
            let menu = Menu::with_items(app, &[&settings_i, &quit_i])?;

            let icon = app
                .default_window_icon()
                .cloned()
                .ok_or("Failed to get window icon")?;

            let _tray = TrayIconBuilder::new()
                .icon(icon)
                .menu(&menu)
                .show_menu_on_left_click(false)
                .tooltip("SnapKit")
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "settings" => {
                        if app.get_webview_window("settings").is_none() {
                            let _ = WebviewWindowBuilder::new(
                                app,
                                "settings",
                                WebviewUrl::App("index.html?mode=settings".into()),
                            )
                            .title("SnapKit 设置")
                            .inner_size(500.0, 400.0)
                            .resizable(true)
                            .devtools(true)
                            .build();
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            let global_shortcut = app.global_shortcut();
            
            eprintln!("[Rust] 开始注册快捷键...");
            let _ = global_shortcut.unregister(screenshot_shortcut);

            let app_handle_clone = app_handle.clone();
            match global_shortcut.on_shortcut(screenshot_shortcut, move |_app, shortcut, event| {
                eprintln!("[Rust] 快捷键事件触发！shortcut={:?}, state={:?}", shortcut, event.state);
                if event.state == ShortcutState::Pressed {
                    eprintln!("[Rust] Alt+F3 被按下，准备打开截图窗口");
                    if app_handle_clone.get_webview_window("screenshot_overlay").is_none() {
                        eprintln!("[Rust] 截图窗口不存在，开始创建");
                        if let Err(e) = screenshot::open_screenshot_window(app_handle_clone.clone(), false) {
                            eprintln!("[Rust] 创建截图窗口失败: {}", e);
                        }
                    } else {
                        eprintln!("[Rust] 截图窗口已存在");
                    }
                }
            }) {
                Ok(_) => eprintln!("[Rust] Alt+F3 快捷键注册成功"),
                Err(e) => eprintln!("[Rust] Alt+F3 快捷键注册失败: {}", e),
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            screenshot::screenshot,
            screenshot::screenshot_and_copy,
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
