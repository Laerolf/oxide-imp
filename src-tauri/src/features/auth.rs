use octocrab::Octocrab;

use crate::{
    features::{auth::PersistedPasswordKey::Pat, user::domain::User},
    shared::session::Session,
};

const KEYRING_SERVICE_NAME: &str = "oxide-imp";

/// A key representing a persisted password.
#[derive(Debug, Clone, Copy)]
enum PersistedPasswordKey {
    /// A GitHub user PAT.
    Pat,
}

impl PersistedPasswordKey {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pat => "github-pat",
        }
    }
}

impl std::fmt::Display for PersistedPasswordKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The app's authentication service.
#[derive(Default)]
pub struct AuthService;

impl AuthService {
    /// Persists a password in the OS credential manager.
    fn persist_password(&self, key: PersistedPasswordKey, value: &str) -> Result<(), String> {
        println!(
            "Persisting a password in the OS credential manager [service='{KEYRING_SERVICE_NAME}'][key='{key}']"
        );

        keyring::Entry::new(KEYRING_SERVICE_NAME, &key.to_string())
            .and_then(|entry| entry.set_password(&value))
            .map_err(|error| format!("Failed to persist a password in the OS credential manager [service='{KEYRING_SERVICE_NAME}'][item='{key}'][error={error:?}]"))?;

        println!("Persisted! [service='{KEYRING_SERVICE_NAME}'][item='{key}']");

        Ok(())
    }

    /// Retrieves a persisted password from the OS credential manager.
    fn get_persisted_password(&self, key: PersistedPasswordKey) -> Result<String, String> {
        println!(
            "Retrieving a persisted password from the OS credential manager [service='{KEYRING_SERVICE_NAME}'][key='{key}']"
        );

        let value = keyring::Entry::new(KEYRING_SERVICE_NAME, &key.to_string())
            .and_then(|entry| entry.get_password())
            .map_err(|error| format!("Failed to retrieve a persisted password from the OS credential manager [service='{KEYRING_SERVICE_NAME}'][item='{key}'][error={error:?}]"))?;

        println!("Retrieved! [service='{KEYRING_SERVICE_NAME}'][item='{key}']");

        Ok(value)
    }

    /// Restores a [`Session`] based on a persisted GitHub PAT.
    pub async fn restore_session(&self) -> Result<Session, String> {
        let pat = self.get_persisted_password(Pat)?;

        let github_client = Octocrab::builder()
            .personal_token(pat)
            .build()
            .map_err(|error| format!("Failed to create a GitHub client with the persisted password: [error={error:?}]"))?;

        let author = github_client
            .current()
            .user()
            .await
            // TODO: Improve GitHub error?
            .map_err(|_error| {
                format!("GitHub rejected the persisted password: [error=Invalid credentials!]")
            })?;

        Ok(Session::new(&github_client, &User::from(&author), &[], &[]))
    }

    /// Creates a [`Session`] based on a GitHub PAT.
    pub async fn create_pat_session(&self, pat: &str) -> Result<Session, String> {
        let github_client = Octocrab::builder()
            .personal_token(pat)
            .build()
            .map_err(|error| format!("Failed to create a GitHub client: [error={error:?}]"))?;

        let author = github_client
            .current()
            .user()
            .await
            // TODO: Improve GitHub error?
            .map_err(|_error| format!("GitHub rejected the token: [error=Invalid credentials!]"))?;

        self.persist_password(Pat, pat)?;

        Ok(Session::new(&github_client, &User::from(&author), &[], &[]))
    }
}
