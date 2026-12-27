use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};
use url::Url;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate, Times};

use crate::domain::{AccessGrant, Platform};
use crate::error::{CoreError, CoreResult};
use crate::platforms::instagram::InstagramClient;
use crate::platforms::oauth::{Authority, Endpoints};
use crate::platforms::services::Services;
use crate::platforms::transport::Transport;
use crate::platforms::youtube::YoutubeClient;
use crate::platforms::{Accesses, Browser, Connections};
use crate::secrets::{Secret, SecretStore};
use crate::tests::support::FixedClock;

pub const MEMBER: u32 = 101;
pub const OTHER_MEMBER: u32 = 202;
pub const NOW: &str = "2026-03-10T12:00:00Z";

pub const CLIENT_ID: &str = "1234-abcd.apps.googleusercontent.com";
pub const CLIENT_SECRET: &str = "SECRETclientsecret";
pub const CODE: &str = "SECRETcode/with+signs";
pub const ACCESS_TOKEN: &str = "SECRETaccesstoken";
pub const REFRESH_TOKEN: &str = "SECRETrefreshtoken";
pub const LONG_TOKEN: &str = "SECRETlongtoken";
pub const RENEWED_TOKEN: &str = "SECRETrenewedtoken";

pub const ALL_SCOPES: &str = "https://www.googleapis.com/auth/yt-analytics.readonly \
                              https://www.googleapis.com/auth/youtube.readonly";

pub fn secret(text: &str) -> Secret {
    Secret::new(text.to_owned())
}

pub fn client_grant() -> AccessGrant {
    AccessGrant::Client {
        client_id: CLIENT_ID.to_owned(),
        client_secret: CLIENT_SECRET.to_owned(),
    }
}

pub fn token_grant(token: &str) -> AccessGrant {
    AccessGrant::Token {
        token: token.to_owned(),
    }
}

/// Credential store that only lives in memory, and refuses the entries it is told to.
#[derive(Default)]
pub struct MemoryStore {
    pub entries: Mutex<HashMap<String, Secret>>,
    pub refused: Mutex<Option<String>>,
}

impl MemoryStore {
    pub fn text(&self, name: &str) -> Option<String> {
        let entries = self.entries.lock().unwrap();
        entries.get(name).map(|entry| entry.expose().to_owned())
    }

    pub fn put(&self, name: &str, value: &Value) {
        let entry = Secret::new(value.to_string());
        self.entries.lock().unwrap().insert(name.to_owned(), entry);
    }
}

impl SecretStore for MemoryStore {
    fn read(&self, name: &str) -> CoreResult<Option<Secret>> {
        Ok(self.entries.lock().unwrap().get(name).cloned())
    }

    fn write(&self, name: &str, secret: &Secret) -> CoreResult<()> {
        if self.refused.lock().unwrap().as_deref() == Some(name) {
            return Err(CoreError::System("the store is locked".to_owned()));
        }
        let mut entries = self.entries.lock().unwrap();
        entries.insert(name.to_owned(), secret.clone());
        Ok(())
    }

    fn delete(&self, name: &str) -> CoreResult<()> {
        if self.refused.lock().unwrap().as_deref() == Some(name) {
            return Err(CoreError::System("the store is locked".to_owned()));
        }
        self.entries.lock().unwrap().remove(name);
        Ok(())
    }
}

/// What the user does on the consent page.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Visitor {
    Agrees,
    Declines,
    Leaves,
}

pub struct FakeBrowser {
    pub visitor: Mutex<Visitor>,
    pub pages: Mutex<Vec<Url>>,
}

impl FakeBrowser {
    pub fn parameter(&self, name: &str) -> Option<String> {
        let pages = self.pages.lock().unwrap();
        parameter(pages.last()?, name)
    }
}

impl Browser for FakeBrowser {
    fn open(&self, url: &str) -> CoreResult<()> {
        let page = Url::parse(url).unwrap();
        let address = Url::parse(&parameter(&page, "redirect_uri").unwrap()).unwrap();
        let host = format!("127.0.0.1:{}", address.port().unwrap());
        let state = parameter(&page, "state").unwrap();
        self.pages.lock().unwrap().push(page);
        let answer = match *self.visitor.lock().unwrap() {
            Visitor::Agrees => ("code", CODE),
            Visitor::Declines => ("error", "access_denied"),
            Visitor::Leaves => return Ok(()),
        };
        let parameters = [("state", state.as_str()), answer];
        let target = Url::parse_with_params("http://127.0.0.1/", &parameters).unwrap();
        let target = format!("/?{}", target.query().unwrap());
        std::thread::spawn(move || visit(&host, &target));
        Ok(())
    }
}

fn parameter(url: &Url, name: &str) -> Option<String> {
    let mut pairs = url.query_pairs();
    pairs.find_map(|(key, value)| (key == name).then(|| value.into_owned()))
}

pub fn visit(host: &str, target: &str) -> String {
    send(
        host,
        &format!("GET {target} HTTP/1.1\r\nHost: {host}\r\n\r\n"),
    )
}

pub fn send(host: &str, request: &str) -> String {
    let mut stream = TcpStream::connect(host).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer
}

/// Accesses whose platforms are all played by `server`.
pub struct Stage {
    pub server: MockServer,
    pub store: Arc<MemoryStore>,
    pub clock: Arc<FixedClock>,
    pub browser: Arc<FakeBrowser>,
    pub accesses: Arc<Accesses>,
}

impl Stage {
    pub async fn new() -> Self {
        Self::with_patience(Duration::from_secs(20)).await
    }

    pub async fn with_patience(patience: Duration) -> Self {
        let server = MockServer::start().await;
        let store = Arc::new(MemoryStore::default());
        let clock = Arc::new(FixedClock::new(NOW, "UTC0"));
        let browser = Arc::new(FakeBrowser {
            visitor: Mutex::new(Visitor::Agrees),
            pages: Mutex::default(),
        });
        let accesses = Accesses::with_services(
            services(&server.uri(), patience),
            Arc::clone(&store) as _,
            Arc::clone(&clock) as _,
            Arc::clone(&browser) as _,
        );
        Self {
            server,
            store,
            clock,
            browser,
            accesses: Arc::new(accesses),
        }
    }

    pub async fn answers(&self, verb: &str, route: &str, answer: ResponseTemplate) {
        self.expects(verb, route, answer, 0..).await;
    }

    pub async fn expects(
        &self,
        verb: &str,
        route: &str,
        answer: ResponseTemplate,
        times: impl Into<Times>,
    ) {
        Mock::given(method(verb))
            .and(path(route))
            .respond_with(answer)
            .expect(times)
            .mount(&self.server)
            .await;
    }

    pub async fn requests(&self, route: &str) -> Vec<Request> {
        let received = self.server.received_requests().await.unwrap();
        let mut requests: Vec<_> = received;
        requests.retain(|request| request.url.path() == route);
        requests
    }

    /// Google accepts everything.
    pub async fn google(&self) {
        self.answers("POST", "/token", google_token(ALL_SCOPES))
            .await;
        self.answers("GET", "/data/channels", youtube_channel())
            .await;
    }

    /// Forgets an access, then has it withdrawn.
    pub async fn part(&self, member_id: u32, platform: Platform) {
        let access = self.accesses.forget(member_id, platform).await.unwrap();
        if let Some(access) = access {
            self.accesses.withdraw(platform, access).await;
        }
    }

    pub async fn connect_youtube(&self, member_id: u32) {
        let grant = self
            .accesses
            .grant(member_id, Platform::Youtube, client_grant());
        grant.await.unwrap();
    }
}

pub fn services(address: &str, patience: Duration) -> Services {
    let transport = Transport::new("1.2.3").unwrap();
    let endpoints = Endpoints {
        authorize: format!("{address}/authorize"),
        token: format!("{address}/token"),
        revoke: format!("{address}/revoke"),
    };
    let (data, analytics) = (format!("{address}/data"), format!("{address}/analytics"));
    Services {
        youtube: YoutubeClient::new(transport.clone(), &data, &analytics),
        google: Authority::new(transport.clone(), endpoints, patience),
        instagram: InstagramClient::new(transport, &format!("{address}/instagram")),
    }
}

pub fn ok(body: &Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(body)
}

pub fn google_token(scopes: &str) -> ResponseTemplate {
    ok(&json!({
        "access_token": ACCESS_TOKEN, "expires_in": 3599, "refresh_token": REFRESH_TOKEN,
        "scope": scopes, "token_type": "Bearer"
    }))
}

pub fn google_error(status: u16, reason: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(json!({ "error": {
        "code": status, "message": "some text",
        "errors": [{ "message": "some text", "domain": "global", "reason": reason }]
    } }))
}

pub fn instagram_error(status: u16, code: i64) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(json!({ "error": {
        "message": "some text", "type": "OAuthException", "code": code, "fbtrace_id": "abc"
    } }))
}

pub fn youtube_channel() -> ResponseTemplate {
    ok(&json!({ "items": [{
        "id": "UCsome", "snippet": { "title": "Some Channel" },
        "statistics": { "subscriberCount": "1230", "videoCount": "3", "viewCount": "9" },
        "contentDetails": { "relatedPlaylists": { "likes": "LL", "uploads": "UUsome" } }
    }] }))
}

pub fn instagram_account() -> ResponseTemplate {
    ok(
        &json!({ "user_id": "17841400000000001", "username": "some.author", "id": "42",
        "followers_count": 77 }),
    )
}
