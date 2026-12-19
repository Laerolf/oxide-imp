use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

#[tauri::command]
pub fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
pub fn show_window(app: AppHandle, label: &str) {
    if let Some(window) = app.get_webview_window(label) {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[tauri::command]
pub fn notify(app: AppHandle) {
    app.notification()
        .builder()
        .title("oxide-imp")
        .body("I only see evil!")
        .show()
        .unwrap();
}
