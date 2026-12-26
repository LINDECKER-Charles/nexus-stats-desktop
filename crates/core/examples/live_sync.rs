//! Synchronises a real account into a temporary folder and prints what came back.
//!
//! `cargo run -p nexus-stats-core --example live_sync -- <username or profile URL>`

use std::error::Error;
use std::sync::Arc;
use std::time::Instant;

use nexus_stats_core::clock::SystemClock;
use nexus_stats_core::nexus::NexusClient;
use nexus_stats_core::{Profiles, StatsService};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let query = std::env::args()
        .nth(1)
        .ok_or("usage: live_sync <username or profile URL>")?;
    let directory = tempfile::tempdir()?;
    let profiles = Profiles::open(
        directory.path(),
        Arc::new(NexusClient::new(env!("CARGO_PKG_VERSION"))?),
        Arc::new(SystemClock),
    )?;

    let account = profiles.find_account(&query).await?;
    profiles.add(account.member_id).await?;
    let service = profiles.service(account.member_id).await?;
    for run in ["first", "second"] {
        let started = Instant::now();
        let outcome = service.sync().await?;
        println!(
            "{run} sync in {:?}: {:?}",
            started.elapsed(),
            outcome.report
        );
    }
    print_statistics(&service).await
}

async fn print_statistics(service: &StatsService) -> Result<(), Box<dyn Error>> {
    let dashboard = service.dashboard().await?;
    println!("totals: {:?}", dashboard.totals);
    println!("today: {:?}", dashboard.today.totals);
    let endorsements: u32 = dashboard
        .history
        .iter()
        .filter_map(|point| point.endorsements)
        .sum();
    println!("endorsements over the last 30 days: {endorsements}");
    for month in &dashboard.monthly {
        println!(
            "{}-{:02}: {} downloads, {} unique",
            month.year, month.month, month.downloads, month.unique_downloads
        );
    }
    for item in service.mods().await? {
        println!(
            "{:>10} downloads {:>7} endorsements  {}",
            item.downloads, item.endorsements, item.reference.name
        );
    }
    Ok(())
}
