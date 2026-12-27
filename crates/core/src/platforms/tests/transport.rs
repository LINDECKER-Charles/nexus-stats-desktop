use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::support::{ACCESS_TOKEN, REFRESH_TOKEN, secret};
use crate::platforms::transport::Transport;

#[tokio::test]
async fn never_takes_a_token_to_another_address() {
    let (first, second) = (MockServer::start().await, MockServer::start().await);
    let elsewhere = format!("{}/elsewhere", second.uri());
    for status in [301, 302, 303, 307, 308] {
        first.reset().await;
        let moved = ResponseTemplate::new(status).insert_header("Location", elsewhere.as_str());
        Mock::given(any()).respond_with(moved).mount(&first).await;
        let transport = Transport::new("1.2.3").unwrap();
        let address = first.uri();
        let token = secret(ACCESS_TOKEN);
        let read = transport.get(&address, &[], &token).await;
        assert_eq!(read.unwrap().status.as_u16(), status);
        let form = [("token", REFRESH_TOKEN)];
        let sent = transport.post_form(&address, &form).await;
        assert_eq!(sent.unwrap().status.as_u16(), status);
    }
    assert!(second.received_requests().await.unwrap().is_empty());
}
