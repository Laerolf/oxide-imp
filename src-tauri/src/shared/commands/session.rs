use tauri::State;

use crate::{
    features::{pull_request::dto::PullRequestDto, user::dto::UserDto},
    shared::context::AppContext,
};

#[tauri::command]
pub fn user(context: State<'_, AppContext>) -> Result<UserDto, String> {
    context
        .user()
        .map_err(|error| format!("Failed to get the user of the current Session [error={error:?}]"))
        .map(|user| UserDto::from(&user))
}

#[tauri::command]
pub fn assigned_pull_request_reviews(
    context: State<'_, AppContext>,
) -> Result<Vec<PullRequestDto>, String> {
    context
        .assigned_pull_request_reviews()
        .map_err(|error| format!("Failed to get the assigned pull-request reviews of the current Session [error={error:?}]"))
        .map(|pull_requests| pull_requests.iter().map(|pull_request| PullRequestDto::from(pull_request)).collect())
}

#[tauri::command]
pub fn own_pull_requests(context: State<'_, AppContext>) -> Result<Vec<PullRequestDto>, String> {
    context
        .own_pull_requests()
        .map_err(|error| {
            format!("Failed to get the own pull-requests of the current Session [error={error:?}]")
        })
        .map(|pull_requests| {
            pull_requests
                .iter()
                .map(|pull_request| PullRequestDto::from(pull_request))
                .collect()
        })
}
