use tauri::State;

use crate::shared::context::AppContext;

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
