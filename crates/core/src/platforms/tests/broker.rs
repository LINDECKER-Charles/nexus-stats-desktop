//! The only HTTP service here is the local stand-in for the channel API.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};
use tokio::sync::Notify;

use super::accesses::{GOOGLE_ACCESS, stored_google};
use super::support::{
    ACCESS_TOKEN, CLIENT_ID, CLIENT_SECRET, CODE, LONG_TOKEN, MEMBER, REFRESH_TOKEN, RENEWED_TOKEN,
    Stage, TIKTOK_KEY, instagram_account, secret, tiktok_grant, token_grant,
};
use crate::domain::{AccessGrant, Platform};
use crate::error::{CoreError, CoreResult};
use crate::platforms::{BrokerCode, Connections, SocialBroker};
use crate::secrets::{Secret, SecretStore};

#[derive(Default)]
struct Broker {
    managed: AtomicBool,
    offline: AtomicBool,
    pause: AtomicBool,
    importing: Notify,
    resume: Notify,
    imports: AtomicUsize,
    removals: AtomicUsize,
    code: Mutex<Option<BrokerCode>>,
    channel: Mutex<Option<String>>,
}

impl Broker {
    fn check(&self) -> CoreResult<()> {
        if self.offline.load(Ordering::SeqCst) {
            // Simulate an irresponsible transport quoting confidential input.
            return Err(CoreError::Network(REFRESH_TOKEN.to_owned()));
        }
        Ok(())
    }
}

#[async_trait]
impl SocialBroker for Broker {
    fn client_id(&self, platform: Platform) -> Option<String> {
        Some(
            match platform {
                Platform::Youtube => CLIENT_ID,
                Platform::Tiktok => TIKTOK_KEY,
                Platform::Instagram => panic!("Instagram is autonomous"),
            }
            .to_owned(),
        )
    }

    async fn token(
        &self,
        member: u32,
        platform: Platform,
        refused: Option<&Secret>,
    ) -> CoreResult<Option<Secret>> {
        assert_eq!(member, MEMBER);
        assert_ne!(platform, Platform::Instagram);
        self.check()?;
        if !self.managed.load(Ordering::SeqCst) {
            return Ok(None);
        }
        if let Some(previous) = refused {
            assert_eq!(previous, &secret(ACCESS_TOKEN));
            return Ok(Some(secret(RENEWED_TOKEN)));
        }
        Ok(Some(secret(ACCESS_TOKEN)))
    }

    async fn import(
        &self,
        member: u32,
        platform: Platform,
        external_id: &str,
        client_id: &str,
        refresh: &Secret,
    ) -> CoreResult<bool> {
        assert_eq!(member, MEMBER);
        assert_eq!(self.client_id(platform).as_deref(), Some(client_id));
        assert_eq!(refresh, &secret(REFRESH_TOKEN));
        self.imports.fetch_add(1, Ordering::SeqCst);
        if self.pause.load(Ordering::SeqCst) {
            self.importing.notify_one();
            self.resume.notified().await;
        }
        self.check()?;
        if external_id == "wrong-channel" {
            return Ok(false);
        }
        self.managed.store(true, Ordering::SeqCst);
        Ok(true)
    }

    async fn exchange(&self, _: u32, _: Platform, request: BrokerCode) -> CoreResult<Secret> {
        *self.code.lock().unwrap() = Some(request);
        Ok(secret(ACCESS_TOKEN))
    }

    async fn confirm(&self, _: u32, _: Platform, external_id: &str) -> CoreResult<()> {
        self.check()?;
        *self.channel.lock().unwrap() = Some(external_id.to_owned());
        self.managed.store(true, Ordering::SeqCst);
        Ok(())
    }

    async fn remove(&self, _: u32, platform: Platform) -> CoreResult<bool> {
        assert_ne!(platform, Platform::Instagram);
        self.check()?;
        if self.managed.swap(false, Ordering::SeqCst) {
            self.removals.fetch_add(1, Ordering::SeqCst);
            return Ok(true);
        }
        Ok(false)
    }
}

async fn setup() -> (Stage, Arc<Broker>) {
    let mut stage = Stage::new().await;
    let broker = Arc::new(Broker::default());
    let accesses = Arc::into_inner(stage.accesses).unwrap();
    stage.accesses = Arc::new(accesses.with_broker(broker.clone()));
    (stage, broker)
}

#[tokio::test]
async fn known_client_sends_the_browser_proof_to_the_broker_and_keeps_no_secrets() {
    let (stage, broker) = setup().await;
    stage.google().await;
    let platforms = stage.accesses.platform_access().await.unwrap();
    assert!(platforms.iter().all(|p| p.client_known));
    let channel = stage
        .accesses
        .grant(MEMBER, Platform::Youtube, AccessGrant::KnownClient)
        .await
        .unwrap();
    assert_eq!(channel.external_id, "UCsome");
    assert_eq!(broker.channel.lock().unwrap().as_deref(), Some("UCsome"));
    assert!(stage.requests("/token").await.is_empty());
    assert!(stage.store.entries.lock().unwrap().is_empty());
    let code = broker.code.lock().unwrap().take().unwrap();
    assert_eq!(code.code, secret(CODE));
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(code.verifier.expose()));
    assert_eq!(stage.browser.parameter("code_challenge"), Some(challenge));
    assert_eq!(
        stage.browser.parameter("redirect_uri"),
        Some(code.redirect_uri)
    );
    assert_eq!(
        stage.browser.parameter("client_id").as_deref(),
        Some(CLIENT_ID)
    );
}

#[tokio::test]
async fn migration_and_rotation_are_serialised_and_only_the_server_renews_and_revokes() {
    let (stage, broker) = setup().await;
    stage.tiktok().await;
    let platform = Platform::Tiktok;
    stage
        .accesses
        .grant(MEMBER, platform, tiktok_grant())
        .await
        .unwrap();
    assert!(
        broker.code.lock().unwrap().is_none(),
        "explicit credentials stay local"
    );
    stage.clock.set("2026-03-12T12:00:00Z");
    broker.pause.store(true, Ordering::SeqCst);
    let access = stage.accesses.clone();
    let migrating =
        tokio::spawn(async move { access.migrate(MEMBER, platform, "some-union-id").await });
    broker.importing.notified().await;
    let access = stage.accesses.clone();
    let pending = tokio::spawn(async move { access.token(MEMBER, platform).await });
    tokio::task::yield_now().await;
    assert!(!pending.is_finished());
    assert!(stage.store.text("access/101/tiktok").is_some());
    broker.resume.notify_one();
    assert!(migrating.await.unwrap().unwrap());
    assert_eq!(pending.await.unwrap().unwrap(), secret(ACCESS_TOKEN));
    assert!(stage.store.text("access/101/tiktok").is_none());
    let next = stage
        .accesses
        .renew(MEMBER, platform, &secret(ACCESS_TOKEN))
        .await;
    assert_eq!(next.unwrap(), secret(RENEWED_TOKEN));
    assert_eq!(stage.requests("/tiktok/token").await.len(), 1);
    stage.part(MEMBER, platform).await;
    assert_eq!(broker.removals.load(Ordering::SeqCst), 1);
    assert!(stage.requests("/tiktok/revoke").await.is_empty());
}

#[tokio::test]
async fn a_lost_acknowledgment_leaves_the_store_intact_and_stops_local_rotation() {
    let (stage, broker) = setup().await;
    stage.google().await;
    stage.connect_youtube(MEMBER).await;
    let kept = stage.store.read(GOOGLE_ACCESS).unwrap();
    let migrate = || stage.accesses.migrate(MEMBER, Platform::Youtube, "UCsome");
    broker.offline.store(true, Ordering::SeqCst);
    let failure = migrate().await.unwrap_err();
    assert!(matches!(failure, CoreError::Network(_)));
    assert!(
        stage
            .accesses
            .token(MEMBER, Platform::Youtube)
            .await
            .is_err()
    );
    assert!(!format!("{failure:?} {:?}", failure.to_ipc()).contains(REFRESH_TOKEN));
    assert!(
        stage
            .accesses
            .forget(MEMBER, Platform::Youtube)
            .await
            .is_err()
    );
    assert_eq!(stage.store.read(GOOGLE_ACCESS).unwrap(), kept);
    broker.offline.store(false, Ordering::SeqCst);
    let result = stage.accesses.token(MEMBER, Platform::Youtube).await;
    assert!(matches!(result, Err(CoreError::PlatformUnavailable(_))));
    assert_eq!(stage.requests("/token").await.len(), 1);
    assert!(migrate().await.unwrap());
    assert!(stage.store.text(GOOGLE_ACCESS).is_none());
}

#[tokio::test]
async fn neither_another_client_nor_another_channel_can_take_the_local_access() {
    let (stage, broker) = setup().await;
    let different = "other.apps.googleusercontent.com";
    stage
        .store
        .put(GOOGLE_ACCESS, &stored_google(different, CLIENT_SECRET));
    let migrate = || {
        stage
            .accesses
            .migrate(MEMBER, Platform::Youtube, "wrong-channel")
    };
    assert!(!migrate().await.unwrap());
    assert_eq!(broker.imports.load(Ordering::SeqCst), 0);
    stage
        .store
        .put(GOOGLE_ACCESS, &stored_google(CLIENT_ID, CLIENT_SECRET));
    assert!(!migrate().await.unwrap());
    assert_eq!(broker.imports.load(Ordering::SeqCst), 1);
    assert!(stage.store.text(GOOGLE_ACCESS).is_some());
}

#[tokio::test]
async fn an_unconfirmed_browser_connection_cannot_erase_the_former_access() {
    let (stage, broker) = setup().await;
    stage.google().await;
    stage.connect_youtube(MEMBER).await;
    let before = stage.store.text(GOOGLE_ACCESS);
    broker.offline.store(true, Ordering::SeqCst);
    let result = stage
        .accesses
        .grant(MEMBER, Platform::Youtube, AccessGrant::KnownClient)
        .await;
    assert!(result.is_err());
    assert!(before.is_some() && stage.store.text(GOOGLE_ACCESS) == before);
}

#[tokio::test]
async fn instagram_never_contacts_the_broker() {
    let (stage, broker) = setup().await;
    stage
        .answers("GET", "/instagram/v27.0/me", instagram_account())
        .await;
    let platform = Platform::Instagram;
    stage
        .accesses
        .replace(MEMBER, platform, token_grant(LONG_TOKEN))
        .await
        .unwrap();
    assert!(
        !stage
            .accesses
            .migrate(MEMBER, platform, "local")
            .await
            .unwrap()
    );
    assert_eq!(broker.imports.load(Ordering::SeqCst), 0);
    assert_eq!(
        stage.accesses.token(MEMBER, platform).await.unwrap(),
        secret(LONG_TOKEN)
    );
    stage.part(MEMBER, platform).await;
}
