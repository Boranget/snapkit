#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use snapkit_lib::commands::app;
use snapkit_lib::commands::clipboard;
use snapkit_lib::commands::screenshot;
use snapkit_lib::services::config;
use snapkit_lib::core::ScreenshotState;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, Code, Modifiers, ShortcutState};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static SHOULD_EXIT: AtomicBool = AtomicBool::new(false);

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::Destroyed = event {
                eprintln!("[Rust] 窗口 '{}' 已销毁，托盘仍存在", window.label());
            }
        })
        .setup(|app| {
            println!("SnapKit initialized");
            let _config = config::load_config();
            
            // 初始化截图状态管理
            app.manage(Mutex::new(ScreenshotState::new()));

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
                        SHOULD_EXIT.store(true, Ordering::SeqCst);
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
                    eprintln!("[Rust] Alt+F3 被按下，准备先截图再打开窗口");
                    if let Err(e) = screenshot::capture_screen_and_open_window(app_handle_clone.clone()) {
                        eprintln!("[Rust] 截图并打开窗口失败: {}", e);
                    }
                }
            }) {
                Ok(_) => eprintln!("[Rust] Alt+F3 快捷键注册成功"),
                Err(e) => eprintln!("[Rust] Alt+F3 快捷键注册失败: {}", e),
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            screenshot::capture_screen,
            screenshot::capture_region,
            screenshot::list_screens,
            screenshot::screenshot_and_copy,
            screenshot::screenshot_crop,
            screenshot::screenshot_copy,
            screenshot::capture_region_and_copy,
            screenshot::open_screenshot_window,
            screenshot::close_screenshot_window,
            screenshot::show_screenshot_window,
            screenshot::capture_screen_and_open_window,
            screenshot::get_screenshot_data,
            clipboard::copy_text_to_clipboard,
            clipboard::get_clipboard_text,
            app::greet,
            app::get_app_info,
            config::load_config,
            config::save_config,
        ])
        .build(tauri::generate_context!())
        .expect("error while running tauri application")
        .run(|_app_handle, event| match event {
            tauri::RunEvent::ExitRequested { api, .. } => {
                if !SHOULD_EXIT.load(Ordering::SeqCst) {
                    api.prevent_exit();
                }
            }
            _ => {}
        });
}
