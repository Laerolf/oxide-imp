use tauri::{RunEvent, Window};

use crate::tray::register_tray_icon;

mod tray;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn show_window(window: Window) {
    window.show().unwrap();
    window.set_focus().unwrap();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, show_window])
        .setup(|app| {
            register_tray_icon(app).unwrap();
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Error while building oxide-imp!")
        .run(|_app_handle, event| {
            if let RunEvent::ExitRequested { api, code, .. } = event {
                // Prevent exit when the last window closes (code is None), while still allowing explicit app.exit(0) calls (code is Some(0)).
                if code.is_none() {
                    api.prevent_exit();
                }
            }
        });
}
