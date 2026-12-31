use octocrab::Octocrab;

use crate::features::{pull_request::domain::PullRequest, user::domain::User};

/// The current authenticated GitHub session.
pub struct Session {
    /// The [GitHub Client][Octocrab] used for this [`Session`].
    github_client: Octocrab,
    /// The [User] for this [`Session`].
    user: User,
    /// The assigned [pull-request reviews][Vec<PullRequest>] for this [`Session`].
    pub pull_request_reviews: Vec<PullRequest>,
    /// The [pull-requests][Vec<PullRequest>] of the [User] for this [`Session`].
    pub own_pull_requests: Vec<PullRequest>,
}

impl Session {
    /// Creates a new [`Session`].
    pub fn new(
        github_client: &Octocrab,
        user: &User,
        pull_request_reviews: &[PullRequest],
        own_pull_requests: &[PullRequest],
    ) -> Self {
        Self {
            github_client: github_client.clone(),
            user: user.clone(),
            pull_request_reviews: pull_request_reviews.to_vec(),
            own_pull_requests: own_pull_requests.to_vec(),
        }
    }

    pub fn github_client(&self) -> &Octocrab {
        &self.github_client
    }

    pub fn user(&self) -> &User {
        &self.user
    }
}
