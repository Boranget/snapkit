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
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, Code, Modifiers, ShortcutState};

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .setup(|app| {
            println!("SnapKit initialized");
            let _config = config::load_config();

            let screenshot_shortcut = Shortcut::new(Some(Modifiers::ALT), Code::F3);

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

            let global_shortcut = app.global_shortcut();
            
            let _ = global_shortcut.unregister(screenshot_shortcut);

            let app_handle = app.handle().clone();
            let _ = global_shortcut.on_shortcut(screenshot_shortcut, move |_app, _shortcut, event| {
                if event.state == ShortcutState::Pressed {
                    let _ = app_handle.emit("global-shortcut-screenshot", ());
                }
            });

            app.emit("app-ready", ()).ok();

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
