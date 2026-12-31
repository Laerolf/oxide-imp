use tauri::RunEvent;

use crate::shared::{context::AppContext, state::StateManager, tray::register_tray_icon};

mod features;
mod shared;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppContext::default())
        .invoke_handler(tauri::generate_handler![
            shared::commands::show_window,
            shared::commands::notify,
            shared::commands::auth::login_with_pat,
            shared::commands::session::user,
            shared::commands::session::assigned_pull_request_reviews,
            shared::commands::session::own_pull_requests
        ])
        .setup(|app| {
            register_tray_icon(app).unwrap();
            StateManager::initialize(app.handle().clone());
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
