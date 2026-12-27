use tauri::{AppHandle, Manager, State};
use tauri_plugin_notification::NotificationExt;

use crate::{features::user::dto::UserDto, shared::context::AppContext};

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

#[tauri::command]
pub fn user(context: State<'_, AppContext>) -> Result<UserDto, String> {
    context
        .user()
        .map_err(|error| format!("Failed to get the user of the current Session [error={error:?}]"))
        .map(|user| UserDto::from(&user))
}

#[tauri::command]
pub async fn login_with_pat(pat: String, context: State<'_, AppContext>) -> Result<(), String> {
    println!("Attempting to authenticate with a GitHub PAT...");

    let session = context
        .auth_service()
        .create_pat_session(&pat)
        .await
        .inspect_err(|error| println!("Failed to authenticate! [error={error:?}]"))?;

    context
        .set_session(session)
        .map_err(|error| format!("Failed to set a new Session in the context [error={error:?}]"))
        .inspect_err(|error| println!("Failed to authenticate! [error={error:?}]"))?;

    println!("Authenticated!");

    Ok(())
}
