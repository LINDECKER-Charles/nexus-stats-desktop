//! Tells whether Google knows a client and its secret, without asking for any consent.
//!
//! Set `YOUTUBE_CLIENT_ID` and `YOUTUBE_CLIENT_SECRET`, then
//! `cargo run -p nexus-stats-core --example youtube_client`

use std::env;
use std::error::Error;

use nexus_stats_core::platforms::client_check::check_youtube_client;

const PORT: u16 = 47_811;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let version = env!("CARGO_PKG_VERSION");
    let (id, secret) = (
        variable("YOUTUBE_CLIENT_ID")?,
        variable("YOUTUBE_CLIENT_SECRET")?,
    );
    let check = check_youtube_client(version, id, secret, PORT).await?;
    println!("consent page: {}", check.consent_page);
    println!("answer to a made-up code: {}", check.error);
    Ok(())
}

/// `VarError` repeats a value that is not Unicode.
fn variable(name: &str) -> Result<String, String> {
    env::var(name).map_err(|_| format!("{name} is missing or not readable"))
}
