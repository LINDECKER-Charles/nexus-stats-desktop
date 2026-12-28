//! A single fallback collection. The parent supplies a disposable working directory.
use std::io::{self, Read, Write};
use std::process::ExitCode;
use std::sync::Arc;

use nexus_stats_core::clock::SystemClock;
use nexus_stats_core::error::{CoreError, CoreResult};
use nexus_stats_core::nexus::NexusClient;
use nexus_stats_core::{MAX_SNAPSHOT_BYTES, Profiles};

fn parameter(value: Option<String>) -> CoreResult<u32> {
    value
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| CoreError::InvalidInput(String::new()))
}

async fn collect() -> CoreResult<Vec<u8>> {
    let mut args = std::env::args().skip(1);
    let member = parameter(args.next())?;
    let minutes = parameter(args.next())?;
    let mut input = Vec::new();
    io::stdin()
        .take(MAX_SNAPSHOT_BYTES as u64 + 1)
        .read_to_end(&mut input)
        .map_err(|_| CoreError::ConnectionInterrupted)?;
    let directory = std::env::current_dir().map_err(|_| CoreError::ConnectionInterrupted)?;
    let api = Arc::new(NexusClient::new(env!("CARGO_PKG_VERSION"))?);
    let profiles = Profiles::open(&directory, api, Arc::new(SystemClock))?;
    let mut settings = profiles.settings();
    settings.sync_interval_minutes = minutes;
    profiles.update_settings(settings).await?;
    profiles.import_nexus(member, &input).await?;
    let outcome = profiles.sync(member).await?;
    if !outcome.rate_limited {
        let _history = profiles.service(member).await?.backfill(4).await;
    }
    profiles.export_nexus(member).await
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    match collect().await {
        Ok(data) if io::stdout().write_all(&data).is_ok() => ExitCode::SUCCESS,
        Err(CoreError::RateLimited { retry_after_secs }) => {
            println!("{}", retry_after_secs.unwrap_or(120));
            ExitCode::from(75)
        }
        _ => ExitCode::FAILURE,
    }
}
