//! Receives the answer of the consent page: a web server for a single visit of the browser of this
//! computer, on 127.0.0.1 only.
//!
//! Anything on the computer can reach it, so only the request that carries the expected `state`
//! counts. The others are answered and forgotten.

use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use futures_util::StreamExt;
use futures_util::stream::FuturesUnordered;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{sleep, timeout};
use url::form_urlencoded;

use crate::error::{CoreError, CoreResult};
use crate::secrets::Secret;

/// Browsers send the cookies of every other server of 127.0.0.1 along.
const MAX_REQUEST_BYTES: usize = 64 * 1024;
const EXCHANGE_TIMEOUT: Duration = Duration::from_secs(5);
/// Browsers open connections in advance and leave them silent: one must not hold the others back.
const MAX_CONNECTIONS: usize = 16;
const PAUSE_AFTER_FAILURE: Duration = Duration::from_millis(100);
const PAGE: &str = include_str!("loopback/page.html");

pub(super) struct Loopback {
    listener: TcpListener,
    host: String,
    /// The only one answered, as the client registered it.
    path: &'static str,
}

#[derive(Debug)]
pub(super) enum Reply {
    Code(Secret),
    /// The user said no, or the platform did.
    Declined,
}

impl Loopback {
    /// `path` starts and ends with `/`.
    pub async fn open(path: &'static str) -> CoreResult<Self> {
        let refused = |error: std::io::Error| CoreError::System(error.kind().to_string());
        let any_port = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let listener = TcpListener::bind(any_port).await.map_err(refused)?;
        let host = listener.local_addr().map_err(refused)?.to_string();
        Ok(Self {
            listener,
            host,
            path,
        })
    }

    /// As the platforms document it: Google without any path, for which the browser asks `/`.
    pub fn address(&self) -> String {
        let path = if self.path == "/" { "" } else { self.path };
        format!("http://{}{path}", self.host)
    }

    fn expected(&self) -> Expected<'_> {
        Expected {
            host: &self.host,
            path: self.path,
        }
    }

    pub async fn reply(self, state: &Secret) -> Reply {
        let mut visits = FuturesUnordered::new();
        loop {
            tokio::select! {
                visit = self.listener.accept(), if visits.len() < MAX_CONNECTIONS => match visit {
                    Ok((stream, _)) => visits.push(serve(stream, self.expected(), state)),
                    Err(_) => sleep(PAUSE_AFTER_FAILURE).await,
                },
                Some(reply) = visits.next(), if !visits.is_empty() => {
                    if let Some(reply) = reply {
                        return reply;
                    }
                }
            }
        }
    }
}

/// Where the browser is sent back.
#[derive(Clone, Copy)]
struct Expected<'a> {
    host: &'a str,
    path: &'a str,
}

async fn serve(mut stream: TcpStream, expected: Expected<'_>, state: &Secret) -> Option<Reply> {
    let head = timeout(EXCHANGE_TIMEOUT, read_head(&mut stream)).await;
    let outcome = head.ok()??.answer(expected, state);
    let response = match &outcome {
        Ok(_) => page(),
        Err(status) => empty(status),
    };
    // The answer of the platform counts even if the browser left before reading the page.
    let _ = timeout(EXCHANGE_TIMEOUT, async {
        stream.write_all(response.as_bytes()).await?;
        stream.shutdown().await
    })
    .await;
    outcome.ok()
}

/// What comes before the body, which a `GET` does not have.
struct Head(String);

async fn read_head(stream: &mut TcpStream) -> Option<Head> {
    const END: &[u8] = b"\r\n\r\n";
    let mut received = Vec::new();
    let mut chunk = [0; 4096];
    while received.len() < MAX_REQUEST_BYTES {
        let length = stream.read(&mut chunk).await.ok()?;
        if length == 0 {
            return None;
        }
        received.extend_from_slice(&chunk[..length]);
        if received.windows(END.len()).any(|window| window == END) {
            return Some(Head(String::from_utf8_lossy(&received).into_owned()));
        }
    }
    None
}

impl Head {
    fn answer(&self, expected: Expected<'_>, state: &Secret) -> Result<Reply, &'static str> {
        let mut lines = self.0.split("\r\n");
        let mut request = lines.next().unwrap_or_default().split(' ');
        let (method, target) = (request.next(), request.next().unwrap_or_default());
        if method != Some("GET") {
            return Err("405 Method Not Allowed");
        }
        // A web page could reach this server under a name of its own.
        let mut headers = lines.filter_map(|line| line.split_once(':'));
        let host = |(name, value): (&str, &str)| {
            name.eq_ignore_ascii_case("host") && value.trim() == expected.host
        };
        if !headers.any(host) {
            return Err("400 Bad Request");
        }
        match target.split_once('?') {
            Some((path, query)) if path == expected.path => {
                reply(query, state).ok_or("400 Bad Request")
            }
            _ => Err("404 Not Found"),
        }
    }
}

fn reply(query: &str, state: &Secret) -> Option<Reply> {
    let value = |wanted: &str| {
        let mut values = form_urlencoded::parse(query.as_bytes())
            .filter_map(|(name, value)| (name == wanted).then(|| value.into_owned()));
        // Given twice, there is no telling which one is right.
        values.next().filter(|_| values.next().is_none())
    };
    if value("state")? != state.expose() {
        return None;
    }
    let code = value("code").filter(|code| !code.is_empty());
    let declined = || value("error").map(|_| Reply::Declined);
    code.map(|code| Reply::Code(Secret::new(code)))
        .or_else(declined)
}

fn page() -> String {
    response("200 OK", PAGE)
}

fn empty(status: &str) -> String {
    response(status, "")
}

fn response(status: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: text/html; charset=utf-8\r\n\
         Content-Length: {}\r\n\
         Content-Security-Policy: default-src 'none'; frame-ancestors 'none'\r\n\
         Referrer-Policy: no-referrer\r\n\
         X-Content-Type-Options: nosniff\r\n\
         Cache-Control: no-store\r\n\
         Connection: close\r\n\r\n{body}",
        body.len()
    )
}
