use std::sync::RwLock;

use octocrab::Octocrab;

use crate::{
    features::{auth::AuthService, user::domain::User},
    shared::session::Session,
};

/// The state of the application.
#[derive(Default)]
pub struct AppContext {
    auth_service: AuthService,
    session: RwLock<Option<Session>>,
}

impl AppContext {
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

    pub fn auth_service(&self) -> &AuthService {
        &self.auth_service
    }

    pub fn github_client(&self) -> Result<Octocrab, String> {
        self.session
            .read()
            .map_err(|error| format!("Failed to read current app session [error={:?}]", error))?
            .as_ref()
            .map(|session| session.github_client().clone())
            .ok_or_else(|| "Unable to find the GitHub client [error=Not logged in]".to_string())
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
}
