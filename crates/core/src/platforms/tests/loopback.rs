use std::io::Write;
use std::net::TcpStream;
use std::thread::spawn;

use super::support::{secret, send, visit};
use crate::platforms::loopback::{Loopback, Reply};

const STATE: &str = "expected";

/// Host of a server that waits, and its future answer.
async fn waiting() -> (String, tokio::task::JoinHandle<Reply>) {
    let (address, reply) = waiting_on("/").await;
    (address.strip_prefix("http://").unwrap().to_owned(), reply)
}

async fn waiting_on(path: &'static str) -> (String, tokio::task::JoinHandle<Reply>) {
    let loopback = Loopback::open(path).await.unwrap();
    let address = loopback.address();
    let reply = tokio::spawn(async move { loopback.reply(&secret(STATE)).await });
    (address, reply)
}

fn status(answer: &str) -> &str {
    answer.split(' ').nth(1).unwrap_or_default()
}

#[tokio::test]
async fn only_listens_on_this_computer() {
    let (host, reply) = waiting().await;
    assert!(host.starts_with("127.0.0.1:"), "{host}");
    reply.abort();
}

#[tokio::test(flavor = "multi_thread")]
async fn receives_the_code_and_shows_a_static_page() {
    let (host, reply) = waiting().await;
    let target = "/?state=expected&code=4%2F0a%2Bb&scope=<script>";
    let answer = spawn(move || visit(&host, target)).join().unwrap();
    assert!(matches!(reply.await.unwrap(), Reply::Code(code) if code.expose() == "4/0a+b"));
    assert_eq!(status(&answer), "200");
    for text in [
        "You can close this window",
        "Vous pouvez fermer cette fenêtre",
    ] {
        assert!(answer.contains(text), "{text}");
    }
    for text in [
        "script", "4/0a", "4%2F", "expected", "http://", "https://", "src=",
    ] {
        assert!(!answer.contains(text), "{text}");
    }
    assert!(answer.contains("Content-Security-Policy: default-src 'none'"));
    assert!(answer.contains("Cache-Control: no-store"));
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_on_the_path_that_the_client_registered() {
    let (address, reply) = waiting_on("/callback/").await;
    let host = address.strip_prefix("http://").unwrap();
    let host = host.strip_suffix("/callback/").unwrap().to_owned();
    assert!(host.starts_with("127.0.0.1:"), "{host}");
    let answers = spawn(move || {
        let answers = [
            visit(&host, "/?state=expected&code=1"),
            visit(&host, "/callback?state=expected&code=1"),
            visit(&host, "/callback/?state=expected&code=real*0%211"),
        ];
        answers.map(|answer| status(&answer).to_owned())
    });
    assert_eq!(answers.join().unwrap(), ["404", "404", "200"]);
    assert!(matches!(reply.await.unwrap(), Reply::Code(code) if code.expose() == "real*0!1"));
}

#[tokio::test(flavor = "multi_thread")]
async fn tells_a_refusal() {
    let (host, reply) = waiting().await;
    let answer = spawn(move || visit(&host, "/?error=access_denied&state=expected"));
    assert!(matches!(reply.await.unwrap(), Reply::Declined));
    assert_eq!(status(&answer.join().unwrap()), "200");
}

#[tokio::test(flavor = "multi_thread")]
async fn survives_stray_requests() {
    let (host, reply) = waiting().await;
    let server = host.clone();
    let answers = spawn(move || {
        // A browser opens connections in advance; this one stays silent.
        let silent = TcpStream::connect(&server).unwrap();
        let mut hung_up = TcpStream::connect(&server).unwrap();
        hung_up.write_all(b"GET /?state=expected").unwrap();
        drop(hung_up);
        let good = "/?state=expected&code=1";
        let elsewhere = format!("GET {good} HTTP/1.1\r\nHost: evil.example\r\n\r\n");
        let post = format!("POST {good} HTTP/1.1\r\nHost: {server}\r\n\r\n");
        let answers = [
            visit(&server, "/favicon.ico"),
            visit(&server, "/"),
            visit(&server, "/other?state=expected&code=1"),
            visit(&server, "/?state=wrong&code=1"),
            visit(&server, "/?code=1"),
            visit(&server, "/?state=expected"),
            visit(&server, "/?state=expected&code="),
            visit(&server, "/?state=expected&state=expected&code=1"),
            visit(&server, "/?state=expected&code=1&code=2"),
            send(&server, &elsewhere),
            send(&server, &post),
            send(&server, "nonsense\r\n\r\n"),
        ];
        drop(silent);
        answers.map(|answer| status(&answer).to_owned())
    });
    let expected = [
        "404", "404", "404", "400", "400", "400", "400", "400", "400", "400", "405", "405",
    ];
    assert_eq!(answers.join().unwrap(), expected);
    assert!(!reply.is_finished());
    let last = spawn(move || visit(&host, "/?state=expected&code=real"));
    assert!(matches!(reply.await.unwrap(), Reply::Code(code) if code.expose() == "real"));
    last.join().unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn gives_up_on_an_endless_request() {
    let (host, reply) = waiting().await;
    let server = host.clone();
    let flood = spawn(move || {
        let mut stream = TcpStream::connect(&server).unwrap();
        stream.write_all(b"GET / HTTP/1.1\r\n").unwrap();
        let line = format!("X-Long: {}\r\n", "a".repeat(8_000));
        // The server hangs up long before the end.
        (0..1_000).any(|_| stream.write_all(line.as_bytes()).is_err())
    });
    assert!(flood.join().unwrap());
    assert!(!reply.is_finished());
    reply.abort();
}
