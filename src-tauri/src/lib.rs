use tauri::{AppHandle, Manager, RunEvent};

use crate::shared::{context::AppContext, tray::register_tray_icon};

mod features;
mod shared;

/// Restores a [Session] from a persisted password.
async fn restore_session(app_handle: &AppHandle) -> Result<(), String> {
    let context = app_handle.state::<AppContext>();

    let session = context
        .auth_service()
        .restore_session()
        .await
        .inspect_err(|error| {
            println!("Failed to authenticate with a persisted password! [error={error:?}]")
        })?;

    context
        .set_session(session)
        .map_err(|error| format!("Failed to set a new Session in the context [error={error:?}]"))
        .inspect_err(|error| println!("Failed to authenticate! [error={error:?}]"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppContext::default())
        .invoke_handler(tauri::generate_handler![
            shared::commands::show_window,
            shared::commands::notify,
            shared::commands::login_with_pat,
            shared::commands::user
        ])
        .setup(|app| {
            register_tray_icon(app).unwrap();

            let app_handle = app.handle().clone();

            tauri::async_runtime::spawn(async move {
                println!("Attempting to authenticate with a persisted password...");

                match restore_session(&app_handle).await {
                    Ok(()) => println!("Authenticated with a persisted password!"),
                    Err(error) => println!("{error}"),
                }
            });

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
