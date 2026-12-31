use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

pub mod auth;
pub mod session;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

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
