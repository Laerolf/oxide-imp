use octocrab::Octocrab;

use crate::features::user::domain::User;

/// The current authenticated GitHub session.
pub struct Session {
    /// The [GitHub Client][Octocrab] used for this [`Session`].
    github_client: Octocrab,
    /// The user for this [`Session`].
    user: User,
}

impl Session {
    /// Creates a new [`Session`].
    pub fn new(github_client: &Octocrab, user: &User) -> Self {
        Self {
            github_client: github_client.clone(),
            user: user.clone(),
        }
    }

    pub fn github_client(&self) -> &Octocrab {
        &self.github_client
    }

    pub fn user(&self) -> &User {
        &self.user
    }
}
