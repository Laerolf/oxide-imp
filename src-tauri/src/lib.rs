use tauri::RunEvent;

use crate::features::tray::register_tray_icon;

mod features;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            features::commands::greet,
            features::commands::show_window,
            features::commands::notify
        ])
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
