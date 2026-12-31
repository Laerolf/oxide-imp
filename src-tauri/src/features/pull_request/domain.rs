use octocrab::models::issues::Issue;
use serde::Serialize;
use url::Url;

#[derive(Clone, Serialize)]
pub struct PullRequest {
    /// The ID of the [`PullRequest`].
    id: String,
    /// The title of the [`PullRequest`].
    title: String,
    /// The author ID of the [`PullRequest`].
    author_id: String,
    /// The URL to the [`PullRequest`] GitHub page.
    url: String,
    /// The [`Repository`] of the [`PullRequest`].
    repository: Repository,
}

impl PullRequest {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn author_id(&self) -> &str {
        &self.author_id
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn repository(&self) -> &Repository {
        &self.repository
    }
}

impl TryFrom<&Issue> for PullRequest {
    type Error = String;

    fn try_from(value: &Issue) -> Result<Self, Self::Error> {
        let repository = Repository::try_from(&value.repository_url)
            .map_err(|error| format!("Failed to create a pull-request [error='{error}']"))?;

        Ok(Self {
            id: value.number.to_string(),
            title: value.title.clone(),
            author_id: value.user.id.to_string(),
            url: value.html_url.to_string(),
            repository,
        })
    }
}

/// A GitHub repository.
#[derive(Clone, Serialize)]
pub struct Repository {
    /// The URL to the [`Repository`].
    url: String,
    /// The owner of the [`Repository`].
    owner: String,
    /// The name of the [`Repository`].
    name: String,
    /// The full name of the [`Repository`].
    full_name: String,
}

impl Repository {
    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn owner(&self) -> &str {
        &self.url
    }

    pub fn name(&self) -> &str {
        &self.url
    }

    pub fn full_name(&self) -> &str {
        &self.full_name
    }
}

impl TryFrom<&Url> for Repository {
    type Error = String;

    fn try_from(value: &Url) -> Result<Self, Self::Error> {
        let mut segments = value.path_segments().ok_or("URL cannot be a base")?;

        match (segments.next(), segments.next(), segments.next()) {
            (Some("repos"), Some(owner), Some(name)) if !owner.is_empty() && !name.is_empty() => {
                Ok(Self {
                    url: format!("https://github.com/{owner}/{name}"),
                    owner: owner.to_string(),
                    name: name.to_string(),
                    full_name: format!("{owner}/{name}"),
                })
            }
            _ => Err("URL path does not match /repos/{owner}/{name}".to_string()),
        }
    }
}
