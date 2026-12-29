use serde::Serialize;

use crate::features::pull_request::domain::PullRequest;

#[derive(Clone, Serialize)]
pub struct PullRequestDto {
    /// The ID of the [`PullRequestDto`].
    pub id: u64,
    /// The title of the [`PullRequestDto`].
    pub title: String,
    /// The URL to the [`PullRequestDto`] GitHub page.
    pub url: String,
}

impl From<&PullRequest> for PullRequestDto {
    fn from(value: &PullRequest) -> Self {
        Self {
            id: *value.id(),
            title: value.title().to_string(),
            url: value.url().to_string(),
        }
    }
}
