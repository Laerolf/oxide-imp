use std::sync::RwLock;

use octocrab::Octocrab;

use crate::{
    features::{
        auth::AuthService,
        pull_request::{domain::PullRequest, service::PullRequestService},
        user::domain::User,
    },
    shared::session::Session,
};

/// The state of the application.
#[derive(Default)]
pub struct AppContext {
    auth_service: AuthService,
    pull_request_service: PullRequestService,
    session: RwLock<Option<Session>>,
}

impl AppContext {
    pub fn auth_service(&self) -> &AuthService {
        &self.auth_service
    }

    pub fn pull_request_service(&self) -> &PullRequestService {
        &self.pull_request_service
    }

    pub fn github_client(&self) -> Result<Octocrab, String> {
        self.session
            .read()
            .map_err(|error| format!("Failed to read current app session [error={:?}]", error))?
            .as_ref()
            .map(|session| session.github_client().clone())
            .ok_or_else(|| "Unable to find the GitHub client [error=Not logged in]".to_string())
    }

    pub fn user(&self) -> Result<User, String> {
        self.session
            .read()
            .map_err(|error| format!("Failed to read current app session [error={:?}]", error))?
            .as_ref()
            .map(|session| session.user().clone())
            .ok_or_else(|| {
                "Unable to find the current logged-in User [error=Not logged in]".to_string()
            })
    }

    pub fn set_session(&self, session: Session) -> Result<(), String> {
        *self
            .session
            .write()
            .map_err(|error| format!("Failed to write current app session [error={error:?}]"))? =
            Some(session);
        Ok(())
    }

    pub fn clear_session(&self) -> Result<(), String> {
        *self
            .session
            .write()
            .map_err(|error| format!("Failed to write current app session [error={error:?}]"))? =
            None;
        Ok(())
    }

    pub fn assigned_pull_request_reviews(&self) -> Result<Vec<PullRequest>, String> {
        self.session
            .read()
            .map_err(|error| format!("Failed to read current app session [error={:?}]", error))?
            .as_ref()
            .map(|session| session.pull_request_reviews.to_vec())
            .ok_or_else(|| "Failed to read the current pull-request reviews".to_string())
    }

    pub fn set_pull_request_reviews(
        &self,
        pull_request_reviews: Vec<PullRequest>,
    ) -> Result<(), String> {
        let mut guard = self
            .session
            .write()
            .map_err(|error| format!("Failed to write current app session [error={error:?}]"))?;

        let session = guard.as_mut().ok_or("Not logged in")?;
        session.pull_request_reviews = pull_request_reviews;
        Ok(())
    }

    pub fn own_pull_requests(&self) -> Result<Vec<PullRequest>, String> {
        self.session
            .read()
            .map_err(|error| format!("Failed to read current app session [error={:?}]", error))?
            .as_ref()
            .map(|session| session.own_pull_requests.to_vec())
            .ok_or_else(|| "Failed to read the current own pull-requests".to_string())
    }

    pub fn set_own_pull_requests(&self, pull_requests: Vec<PullRequest>) -> Result<(), String> {
        let mut guard = self
            .session
            .write()
            .map_err(|error| format!("Failed to write current app session [error={error:?}]"))?;

        let session = guard.as_mut().ok_or("Not logged in")?;
        session.own_pull_requests = pull_requests;
        Ok(())
    }
}
