//! What every client of a web service needs.

use jiff::Timestamp;
use jiff::fmt::rfc2822;
use reqwest::header::{HeaderMap, RETRY_AFTER};

/// Android uses the same checked Mozilla roots for every service, without requiring
/// the platform verifier's separate JVM library. Desktop keeps its native trust store.
pub fn http_client_builder() -> crate::error::CoreResult<reqwest::ClientBuilder> {
    let builder = reqwest::Client::builder();
    #[cfg(target_os = "android")]
    let builder = {
        if rustls::crypto::CryptoProvider::get_default().is_none() {
            let _ = rustls::crypto::ring::default_provider().install_default();
        }
        builder.tls_certs_only(android_roots()?)
    };
    Ok(builder)
}

#[cfg(any(target_os = "android", test))]
fn android_roots() -> crate::error::CoreResult<Vec<reqwest::Certificate>> {
    webpki_root_certs::TLS_SERVER_ROOT_CERTS
        .iter()
        .map(|root| reqwest::Certificate::from_der(root.as_ref()))
        .collect::<Result<_, _>>()
        .map_err(|error| crate::error::CoreError::Internal(describe(error)))
}

/// Name the application gives itself in its requests.
pub const APPLICATION: &str = "nexus-stats-desktop";

/// `Retry-After` holds either a number of seconds or an HTTP date.
pub fn retry_after(headers: &HeaderMap, now: Timestamp) -> Option<u64> {
    let value = headers.get(RETRY_AFTER)?.to_str().ok()?.trim();
    value.parse().ok().or_else(|| {
        let at = rfc2822::parse(value).ok()?.timestamp();
        u64::try_from(at.duration_since(now).as_secs().max(0)).ok()
    })
}

/// `reqwest` keeps the useful part of a failure in the source chain. The address is left out: it
/// may hold a token.
pub fn describe(error: reqwest::Error) -> String {
    let error = error.without_url();
    let mut message = error.to_string();
    let mut source = std::error::Error::source(&error);
    while let Some(cause) = source {
        message = format!("{message}: {cause}");
        source = cause.source();
    }
    message
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn android_trust_store_builds_without_network() {
        let certs = android_roots().unwrap();
        assert!(!certs.is_empty());
        http_client_builder()
            .unwrap()
            .tls_certs_only(certs)
            .build()
            .unwrap();
    }

    #[test]
    fn reads_both_forms_of_retry_after() {
        let now = "2026-03-10T12:00:00Z".parse().unwrap();
        let cases = [
            ("120", Some(120)),
            ("Tue, 10 Mar 2026 12:01:30 GMT", Some(90)),
            ("Tue, 10 Mar 2026 11:00:00 GMT", Some(0)),
            ("soon", None),
        ];
        for (value, expected) in cases {
            let headers = HeaderMap::from_iter([(RETRY_AFTER, value.parse().unwrap())]);
            assert_eq!(retry_after(&headers, now), expected, "{value}");
        }
        assert_eq!(retry_after(&HeaderMap::new(), now), None);
    }
}
