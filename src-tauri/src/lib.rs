use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, RunEvent};
use tokio::time::interval;

use crate::{
    features::pull_request::{domain::PullRequest, dto::PullRequestDto},
    shared::{context::AppContext, tray::register_tray_icon},
};

mod features;
mod shared;

/// Pushes the full list of pull requests to the frontend under `event`.
fn notify(app_handle: &AppHandle, event: &str, pull_requests: &[PullRequest]) {
    let dtos: Vec<PullRequestDto> = pull_requests.iter().map(PullRequestDto::from).collect();

    if let Err(error) = app_handle.emit(event, dtos) {
        println!("Failed to emit '{event}' to the front-end [error='{error}']");
    }
}

/// Restores a [Session] from a persisted password.
async fn restore_session(app_handle: &AppHandle) {
    println!("Attempting to authenticate with a persisted password...");

    let context = app_handle.state::<AppContext>();

    let Ok(session) = context
        .auth_service()
        .restore_session()
        .await
        .inspect_err(|error| {
            println!("Failed to authenticate with a persisted password! [error={error:?}]");
        })
    else {
        return;
    };

    if let Err(error) = context.set_session(session) {
        println!("Failed to set a new Session in the context [error={error}]");
    }

    println!("We are authenticated with a persisted password!");
}

async fn fetch_initial_state(app_handle: &AppHandle) {
    let state = app_handle.state::<AppContext>();

    let client = match state.github_client() {
        Ok(client) => client,
        Err(error) => {
            println!("Failed to fetch the initial state [error='{error}']");
            return;
        }
    };

    let Ok(assigned_reviews) = state
        .pull_request_service()
        .fetch_assigned_reviews(&client)
        .await
    else {
        return;
    };

    match state.set_pull_request_reviews(assigned_reviews) {
        Ok(set) => set,
        Err(error) => {
            println!("Failed to fetch the initial known assigned reviews [error='{error}']");
            return;
        }
    };

    let Ok(own_pull_requests) = state
        .pull_request_service()
        .fetch_own_pull_requests(&client)
        .await
    else {
        return;
    };

    match state.set_own_pull_requests(own_pull_requests) {
        Ok(set) => set,
        Err(error) => {
            println!("Failed to fetch the initial known own pull-requests [error='{error}']");
            return;
        }
    };
}

async fn poll(app_handle: &AppHandle) {
    let mut ticker = interval(Duration::from_secs(30));

    loop {
        ticker.tick().await;

        let state = app_handle.state::<AppContext>();

        let client = match state.github_client() {
            Ok(client) => client,
            Err(error) => {
                println!(
                    "Failed to attempt to poll for newly assigned pull-requests [error='{error}']"
                );
                continue;
            }
        };

        let user = match state.user() {
            Ok(user) => user,
            Err(error) => {
                println!(
                    "Failed to attempt to poll for newly assigned pull-requests [error='{error}']"
                );
                continue;
            }
        };

        let known_reviews = match state.assigned_pull_request_reviews() {
            Ok(known_reviews) => known_reviews,
            Err(error) => {
                println!(
                    "Failed to attempt to poll for newly assigned pull-requests [error='{error}']"
                );
                continue;
            }
        };

        let own_pull_requests = match state.own_pull_requests() {
            Ok(own_pull_requests) => own_pull_requests,
            Err(error) => {
                println!(
                    "Failed to attempt to poll for newly assigned pull-requests [error='{error}']"
                );
                continue;
            }
        };

        let attempt = match state
            .pull_request_service()
            .poll_pull_requests(&client, &known_reviews, &own_pull_requests)
            .await
        {
            Ok(attempt) => attempt,
            Err(error) => {
                println!("Failed to poll pull requests [error={error:?}]");
                continue;
            }
        };

        if attempt.new.is_empty() {
            continue;
        }

        let is_own = |pull_request: &PullRequest| pull_request.author_id() == user.id();

        let has_new_own = attempt.new.iter().any(is_own);
        let has_new_reviews = attempt.new.iter().any(|pull_request| !is_own(pull_request));

        let (own, reviews): (Vec<_>, Vec<_>) = attempt.all.into_iter().partition(is_own);

        if has_new_reviews {
            match state.set_pull_request_reviews(reviews.clone()) {
                Ok(_) => notify(&app_handle, "new-pull-request-reviews", &reviews),
                Err(error) => println!("Failed to store pull request reviews [error={error:?}]"),
            }
        }

        if has_new_own {
            match state.set_own_pull_requests(own.clone()) {
                Ok(_) => notify(&app_handle, "new-pull-requests", &own),
                Err(error) => println!("Failed to store own pull requests [error={error:?}]"),
            }
        }
    }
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
            shared::commands::auth::login_with_pat,
            shared::commands::session::user,
            shared::commands::session::assigned_pull_request_reviews,
            shared::commands::session::own_pull_requests
        ])
        .setup(|app| {
            register_tray_icon(app).unwrap();

            let app_handle = app.handle().clone();

            tauri::async_runtime::spawn(async move {
                restore_session(&app_handle).await;
                fetch_initial_state(&app_handle).await;
                poll(&app_handle).await;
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
