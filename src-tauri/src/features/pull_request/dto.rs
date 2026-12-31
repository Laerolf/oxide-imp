use serde::Serialize;

use crate::features::pull_request::domain::{PullRequest, Repository};

#[derive(Clone, Serialize)]
pub struct PullRequestDto {
    /// The ID of the [`PullRequestDto`].
    pub id: String,
    /// The title of the [`PullRequestDto`].
    pub title: String,
    /// The author ID of the [`PullRequest`].
    pub author_id: String,
    /// The URL to the [`PullRequestDto`] GitHub page.
    pub url: String,
    /// The [`Repository`] of the [`PullRequest`].
    pub repository: RepositoryDto,
}

impl From<&PullRequest> for PullRequestDto {
    fn from(value: &PullRequest) -> Self {
        Self {
            id: value.id().to_string(),
            title: value.title().to_string(),
            author_id: value.author_id().to_string(),
            url: value.url().to_string(),
            repository: RepositoryDto::from(value.repository()),
        }
    }
}

/// A GitHub repository.
#[derive(Clone, Serialize)]
pub struct RepositoryDto {
    /// The URL to the [`RepositoryDto`].
    pub url: String,
    /// The owner of the [`RepositoryDto`].
    pub owner: String,
    /// The name of the [`RepositoryDto`].
    pub name: String,
    /// The full name of the [`RepositoryDto`].
    pub full_name: String,
}

impl From<&Repository> for RepositoryDto {
    fn from(value: &Repository) -> Self {
        Self {
            url: value.url().to_string(),
            owner: value.owner().to_string(),
            name: value.name().to_string(),
            full_name: value.full_name().to_string(),
        }
    }
}
