use octocrab::models::Author;

/// A GitHub user.
#[derive(Clone)]
pub struct User {
    /// The GitHub login name of the [`User`].
    login: String,
    /// The name of the [`User`].
    avatar_url: String,
}

impl User {
    pub fn login(&self) -> &str {
        &self.login
    }

    pub fn avatar_url(&self) -> &str {
        &self.avatar_url
    }
}

impl From<&Author> for User {
    fn from(value: &Author) -> Self {
        Self {
            login: value.login.clone(),
            avatar_url: value.avatar_url.to_string(),
        }
    }
}
