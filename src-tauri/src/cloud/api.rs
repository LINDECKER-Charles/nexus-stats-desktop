use std::time::Duration;

use nexus_stats_core::MAX_SNAPSHOT_BYTES;
use nexus_stats_core::error::CoreError;
use reqwest::{Client, RequestBuilder, StatusCode};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::json;

use super::{Link, Role};

pub const ORIGIN: &str = "https://nexus-stats.charles-lindecker.com/";

#[derive(Clone, Copy)]
pub enum Failure {
    Offline,
    Revoked,
    Race,
}

impl From<CoreError> for Failure {
    fn from(_: CoreError) -> Self {
        Self::Offline
    }
}

pub type Result<T> = std::result::Result<T, Failure>;

#[derive(Deserialize)]
pub struct Pulse {
    pub role: Role,
    pub minutes: u32,
    pub profiles: Vec<Profile>,
    pub epoch: u64,
}

#[derive(Deserialize)]
pub struct Profile {
    pub member: u32,
    pub revision: u64,
    pub digest: String,
    pub due: bool,
    #[serde(default)]
    pub receipts: bool,
}

#[derive(Deserialize)]
struct Pair {
    token: String,
}

#[derive(Deserialize)]
struct Job {
    job: u64,
}

pub(super) async fn send(request: RequestBuilder, limit: usize) -> Result<Vec<u8>> {
    let mut reply = request.send().await.map_err(|_| Failure::Offline)?;
    match reply.status() {
        StatusCode::UNAUTHORIZED => return Err(Failure::Revoked),
        StatusCode::CONFLICT => return Err(Failure::Race),
        status if !status.is_success() => return Err(Failure::Offline),
        _ => {}
    }
    let mut bytes = vec![];
    while let Some(chunk) = reply.chunk().await.map_err(|_| Failure::Offline)? {
        if chunk.len() > limit - bytes.len() {
            return Err(Failure::Offline);
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

pub(super) async fn read<T: DeserializeOwned>(request: RequestBuilder) -> Result<T> {
    let bytes = send(request, 16384).await?;
    serde_json::from_slice(&bytes).map_err(|_| Failure::Offline)
}

pub fn client() -> Result<Client> {
    nexus_stats_core::http_client_builder()?
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(40))
        .build()
        .map_err(|_| Failure::Offline)
}

pub async fn pair(code: &str) -> Result<String> {
    let request = client()?
        .post(format!("{ORIGIN}api/pair"))
        .json(&json!({"code":code}));
    let pair: Pair = read(request).await?;
    if pair.token.len() != 43 || !pair.token.is_ascii() {
        return Err(Failure::Offline);
    }
    Ok(pair.token)
}

pub struct Api<'a> {
    pub client: &'a Client,
    pub token: &'a str,
}

impl Api<'_> {
    pub(super) fn post(&self, path: &str) -> RequestBuilder {
        self.client
            .post(format!("{ORIGIN}api/sync/{path}"))
            .bearer_auth(self.token)
            .header("X-Nexus-Status", "1")
    }

    pub async fn disconnect(&self) -> Result<()> {
        send(self.post("disconnect"), 0).await.map(drop)
    }

    pub async fn pulse(&self, link: &Link, minutes: u32) -> Result<Pulse> {
        read(
            self.post("pulse")
                .json(&json!({"minutes":minutes, "previous":link.minutes})),
        )
        .await
    }

    pub async fn get(&self, profile: &Profile) -> Result<Vec<u8>> {
        send(
            self.post(&format!("get/{}", profile.member))
                .json(&json!({"revision":profile.revision})),
            MAX_SNAPSHOT_BYTES,
        )
        .await
    }

    pub async fn remove(&self, profile: &Profile) -> Result<()> {
        send(
            self.post(&format!("remove/{}", profile.member))
                .json(&json!({"revision":profile.revision})),
            0,
        )
        .await
        .map(drop)
    }

    pub async fn put(&self, id: u32, rev: u64, job: u64, snapshot: Vec<u8>) -> Result<()> {
        send(
            self.post(&format!("put/{id}"))
                .header("X-Revision", rev)
                .header("X-Job", job)
                .header("Content-Type", "application/json")
                .body(snapshot),
            1024,
        )
        .await
        .map(drop)
    }

    pub async fn claim(&self, profile: &Profile, epoch: u64) -> Result<u64> {
        let job: Job = read(
            self.post(&format!("claim/{}", profile.member))
                .json(&json!({"revision":profile.revision,"epoch":epoch})),
        )
        .await?;
        Ok(job.job)
    }

    pub async fn failed(&self, id: u32, job: u64, retry: u64) -> Result<()> {
        send(
            self.post(&format!("failed/{id}"))
                .json(&json!({"job":job,"retry":retry})),
            0,
        )
        .await
        .map(drop)
    }
}
