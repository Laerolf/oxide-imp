use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, RunEvent};
use tokio::time::interval;

use crate::{
    features::pull_request::dto::PullRequestDto,
    shared::{context::AppContext, tray::register_tray_icon},
};

mod features;
mod shared;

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

        let known_reviews = match state.assigned_pull_request_reviews() {
            Ok(known_reviews) => known_reviews,
            Err(error) => {
                println!(
                    "Failed to attempt to poll for newly assigned pull-requests [error='{error}']"
                );
                continue;
            }
        };

        if let Ok(attempt) = state
            .pull_request_service()
            .poll_assigned_reviews(&client, &known_reviews)
            .await
        {
            if attempt.new.is_empty() {
                if state.set_pull_request_reviews(attempt.all.clone()).is_ok() {
                    let all_reviews: Vec<PullRequestDto> = attempt
                        .all
                        .iter()
                        .map(|review| PullRequestDto::from(review))
                        .collect();

                    match app_handle.emit("pull-request-reviews-updated", all_reviews) {
                        Ok(_) => (),
                        Err(error) => {
                            println!(
                                "Failed to attempt to notify the front-end about newly assigned pull-requests [error='{error}']"
                            );
                            continue;
                        }
                    };
                }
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
            shared::commands::session::assigned_pull_request_reviews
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
