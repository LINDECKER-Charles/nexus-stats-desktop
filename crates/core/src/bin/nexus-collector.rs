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
    let with_tracking = args.next().is_some_and(|s| s == "--tracking");
    let mut input = Vec::new();
    io::stdin()
        .take(2 * MAX_SNAPSHOT_BYTES as u64 + 2)
        .read_to_end(&mut input)
        .map_err(|_| CoreError::ConnectionInterrupted)?;
    let directory = std::env::current_dir().map_err(|_| CoreError::ConnectionInterrupted)?;
    let api = Arc::new(NexusClient::new(env!("CARGO_PKG_VERSION"))?);
    let profiles = Profiles::open(&directory, api, Arc::new(SystemClock))?;
    let mut settings = profiles.settings();
    settings.sync_interval_minutes = minutes;
    profiles.update_settings(settings).await?;
    // JSON produced by the core is compact and contains no literal newline in strings.
    let (nexus, tracking) = if with_tracking {
        let split = input
            .iter()
            .position(|b| *b == b'\n')
            .ok_or(CoreError::ConnectionInterrupted)?;
        (&input[..split], Some(&input[split + 1..]))
    } else {
        (input.as_slice(), None)
    };
    profiles
        .import_with_receipts(member, nexus, with_tracking)
        .await?;
    if let Some(raw) = tracking {
        let service = profiles.service(member).await?;
        let defaults = service.export_tracking_sync(member).await?;
        service
            .import_tracking_sync(member, raw, Some(&defaults))
            .await?;
    }
    let outcome = profiles.sync(member).await?;
    if !outcome.rate_limited {
        let _history = profiles.service(member).await?.backfill(4).await;
    }
    let mut out = profiles.export_nexus(member).await?;
    if with_tracking {
        out.push(b'\n');
        out.extend(
            profiles
                .service(member)
                .await?
                .export_tracking_sync(member)
                .await?,
        );
    }
    Ok(out)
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
