//! Accesses that are renewed after a refusal, or forgotten.

use super::accesses::{GOOGLE_ACCESS, stored_google, token};
use super::support::{
    ACCESS_TOKEN, ALL_SCOPES, CLIENT_ID, CLIENT_SECRET, MEMBER, Stage, google_token, secret,
};
use crate::domain::Platform;
use crate::error::CoreError;
use crate::platforms::Connections;

#[tokio::test]
async fn an_access_that_stays_is_not_withdrawn() {
    let stage = Stage::new().await;
    stage.google().await;
    stage.connect_youtube(MEMBER).await;
    *stage.store.refused.lock().unwrap() = Some(GOOGLE_ACCESS.to_owned());
    let kept = stage.accesses.forget(MEMBER, Platform::Youtube).await;
    assert!(matches!(kept, Err(CoreError::System(_))));
    assert!(stage.requests("/revoke").await.is_empty());
}

#[tokio::test]
async fn renews_a_token_that_was_refused_and_no_other() {
    let stage = Stage::new().await;
    stage
        .store
        .put(GOOGLE_ACCESS, &stored_google(CLIENT_ID, CLIENT_SECRET));
    stage
        .answers("POST", "/token", google_token(ALL_SCOPES))
        .await;
    let refused = token(&stage, Platform::Youtube).await.unwrap();
    for (refused, requests) in [("an older one", 1), (refused.as_str(), 2)] {
        let refused = secret(refused);
        let renewed = stage
            .accesses
            .renew(MEMBER, Platform::Youtube, &refused)
            .await;
        assert_eq!(renewed.unwrap().expose(), ACCESS_TOKEN);
        assert_eq!(stage.requests("/token").await.len(), requests);
    }
}

#[tokio::test]
async fn forgets_the_client_without_touching_the_accesses() {
    let stage = Stage::new().await;
    stage.google().await;
    stage.connect_youtube(MEMBER).await;
    let forgotten = stage.accesses.forget_client(Platform::Youtube).await;
    forgotten.unwrap();
    assert_eq!(stage.store.text("client/youtube"), None);
    assert!(stage.store.text(GOOGLE_ACCESS).is_some());
}
