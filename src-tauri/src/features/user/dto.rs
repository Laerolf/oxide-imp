use serde::Serialize;

use crate::features::user::domain::User;

/// A GitHub user DTO.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserDto {
    /// The GitHub login name of the [`UserDto`].
    login: String,
    /// The name of the [`UserDto`].
    avatar_url: String,
}

impl From<&User> for UserDto {
    fn from(value: &User) -> Self {
        Self {
            login: value.login().to_string(),
            avatar_url: value.avatar_url().to_string(),
        }
    }
}
