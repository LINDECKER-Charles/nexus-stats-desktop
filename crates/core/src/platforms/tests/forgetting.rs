//! Accesses that are renewed after a refusal, or forgotten.

use std::sync::Arc;

use super::accesses::{GOOGLE_ACCESS, stored_google, token};
use super::support::{
    ACCESS_TOKEN, ALL_SCOPES, CLIENT_ID, CLIENT_SECRET, MEMBER, Stage, Visitor, google_token,
    secret, visit,
};
use crate::domain::{AccessGrant, Platform};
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
async fn keeps_the_client_again_with_each_access() {
    let stage = Stage::new().await;
    stage.google().await;
    stage.connect_youtube(MEMBER).await;
    let client = stage.store.text("client/youtube");
    *stage.browser.visitor.lock().unwrap() = Visitor::Leaves;
    stage.browser.pages.lock().unwrap().clear();
    let accesses = Arc::clone(&stage.accesses);
    let known = AccessGrant::KnownClient;
    let grant = tokio::spawn(async move { accesses.grant(MEMBER, Platform::Youtube, known).await });
    while stage.browser.pages.lock().unwrap().is_empty() {
        tokio::task::yield_now().await;
    }
    // With the channel of another profile, while the user gives their consent.
    let forgotten = stage.accesses.forget_client(Platform::Youtube).await;
    forgotten.unwrap();
    let address = stage.browser.parameter("redirect_uri").unwrap();
    let nonce = stage.browser.parameter("state").unwrap();
    let host = address.trim_start_matches("http://").trim_end_matches('/');
    let (host, target) = (host.to_owned(), format!("/?state={nonce}&code=anything"));
    std::thread::spawn(move || visit(&host, &target));
    grant.await.unwrap().unwrap();
    assert_eq!(stage.store.text("client/youtube"), client);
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
