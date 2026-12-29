//! Domain logic of Nexus Stats Desktop.
//!
//! This crate knows nothing about Tauri: everything platform-specific (windows, notifications,
//! tray, timers) lives in the application crate, so the same core runs on desktop and mobile.

#![cfg_attr(
    test,
    allow(clippy::unwrap_used, clippy::expect_used, clippy::assert_is_empty)
)]

mod account_query;
mod agent;
mod alerts;
pub mod clock;
mod counters;
mod days;
mod digest;
pub mod domain;
pub mod error;
mod http;
pub mod nexus;
pub mod platforms;
mod profiles;
mod queries;
mod scheduling;
pub mod secrets;
mod service;
mod storage;
mod sync;
#[cfg(test)]
mod tests;
mod validation;
mod videos;

pub use agent::{AgentDesk, DescribedVideo};
pub use http::http_client_builder;
pub use profiles::{MAX_PROFILES, ProfileDigest, Profiles};
pub use scheduling::{SyncCoordinator, SyncObserver, VideoCoordinator};
pub use service::StatsService;
pub use service::replica::MAX_SNAPSHOT_BYTES;
pub use sync::{BackfillOutcome, Notice, SyncOutcome};
pub use videos::ReadingOutcome;
