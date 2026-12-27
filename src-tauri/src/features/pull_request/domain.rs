use octocrab::models::issues::Issue;
use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct PullRequest {
    /// The ID of the [`PullRequest`].
    id: u64,
    /// The title of the [`PullRequest`].
    title: String,
    /// The URL to the [`PullRequest`] GitHub page.
    url: String,
}

impl PullRequest {
    pub fn id(&self) -> &u64 {
        &self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn url(&self) -> &str {
        &self.url
    }
}

impl From<&Issue> for PullRequest {
    fn from(value: &Issue) -> Self {
        Self {
            id: value.number,
            title: value.title.clone(),
            url: value.url.to_string(),
        }
    }
}
