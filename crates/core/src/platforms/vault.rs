//! What is written in the credential store, and under which names.

use std::sync::Arc;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use tokio::task::spawn_blocking;

use super::oauth::Client;
use crate::domain::Platform;
use crate::error::{CoreError, CoreResult};
use crate::secrets::{Secret, SecretStore};

/// Calls of the store may block: none is made on a thread of the runtime.
pub(super) struct Vault(Arc<dyn SecretStore>);

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredClient {
    client_id: String,
    client_secret: String,
}

/// Holds its client too: the one shared by the profiles changes when a second one is connected with
/// another Google account.
pub(super) struct LastingAccess {
    pub client: Client,
    pub refresh: Secret,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredAccess {
    #[serde(flatten)]
    client: StoredClient,
    refresh_token: String,
}

/// Token of Instagram, which is its own means to be renewed.
pub(super) struct LongToken {
    pub token: Secret,
    pub renewed_at: Timestamp,
    pub expires_at: Timestamp,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredToken {
    token: String,
    renewed_at: Timestamp,
    expires_at: Timestamp,
}

pub(super) fn client_name(platform: Platform) -> String {
    format!("client/{}", name(platform))
}

pub(super) fn access_name(member_id: u32, platform: Platform) -> String {
    format!("access/{member_id}/{}", name(platform))
}

const fn name(platform: Platform) -> &'static str {
    match platform {
        Platform::Youtube => "youtube",
        Platform::Instagram => "instagram",
        Platform::Tiktok => "tiktok",
    }
}

impl Vault {
    pub fn new(store: Arc<dyn SecretStore>) -> Self {
        Self(store)
    }

    pub async fn read(&self, name: String) -> CoreResult<Option<Secret>> {
        self.run(move |store| store.read(&name)).await
    }

    pub async fn delete(&self, name: String) -> CoreResult<()> {
        self.run(move |store| store.delete(&name)).await
    }

    /// Writes every entry, or puts the former ones back.
    pub async fn replace(&self, entries: Vec<(String, Secret)>) -> CoreResult<()> {
        self.run(move |store| {
            let mut former = Vec::new();
            for (name, secret) in &entries {
                let written = store.read(name).and_then(|previous| {
                    former.push((name, previous));
                    store.write(name, secret)
                });
                if let Err(error) = written {
                    restore(store, former);
                    return Err(error);
                }
            }
            Ok(())
        })
        .await
    }

    async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce(&dyn SecretStore) -> CoreResult<T> + Send + 'static,
    ) -> CoreResult<T> {
        let store = Arc::clone(&self.0);
        spawn_blocking(move || work(store.as_ref()))
            .await
            .map_err(|_| CoreError::Internal("the credential store stopped".to_owned()))?
    }
}

fn restore(store: &dyn SecretStore, former: Vec<(&String, Option<Secret>)>) {
    for (name, previous) in former {
        let restored = match previous {
            Some(secret) => store.write(name, &secret),
            None => store.delete(name),
        };
        if let Err(error) = restored {
            log::error!("'{name}' could not be put back in the credential store: {error}");
        }
    }
}

impl From<&Client> for StoredClient {
    fn from(client: &Client) -> Self {
        Self {
            client_id: client.id.clone(),
            client_secret: client.secret.expose().to_owned(),
        }
    }
}

impl From<StoredClient> for Client {
    fn from(stored: StoredClient) -> Self {
        Self {
            id: stored.client_id,
            secret: Secret::new(stored.client_secret),
        }
    }
}

impl Client {
    pub fn to_secret(&self) -> CoreResult<Secret> {
        written(&StoredClient::from(self))
    }

    pub fn from_secret(secret: &Secret) -> CoreResult<Self> {
        read_back::<StoredClient>(secret).map(Self::from)
    }
}

impl LastingAccess {
    pub fn to_secret(&self) -> CoreResult<Secret> {
        written(&StoredAccess {
            client: (&self.client).into(),
            refresh_token: self.refresh.expose().to_owned(),
        })
    }

    pub fn from_secret(secret: &Secret) -> CoreResult<Self> {
        let stored: StoredAccess = read_back(secret)?;
        Ok(Self {
            client: stored.client.into(),
            refresh: Secret::new(stored.refresh_token),
        })
    }
}

impl LongToken {
    pub fn to_secret(&self) -> CoreResult<Secret> {
        written(&StoredToken {
            token: self.token.expose().to_owned(),
            renewed_at: self.renewed_at,
            expires_at: self.expires_at,
        })
    }

    pub fn from_secret(secret: &Secret) -> CoreResult<Self> {
        let stored: StoredToken = read_back(secret)?;
        Ok(Self {
            token: Secret::new(stored.token),
            renewed_at: stored.renewed_at,
            expires_at: stored.expires_at,
        })
    }
}

fn written(value: &impl Serialize) -> CoreResult<Secret> {
    serde_json::to_string(value)
        .map(Secret::new)
        .map_err(|_| CoreError::Internal("an access could not be written".to_owned()))
}

/// The cause is not told: `serde` quotes the values it does not expect.
fn read_back<T: for<'de> Deserialize<'de>>(secret: &Secret) -> CoreResult<T> {
    serde_json::from_str(secret.expose())
        .map_err(|_| CoreError::System("damaged entry in the credential store".to_owned()))
}
