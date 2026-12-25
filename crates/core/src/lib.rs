//! Domain logic of Nexus Stats Desktop.
//!
//! This crate knows nothing about Tauri: everything platform-specific (windows, notifications,
//! tray, scheduling) lives in the application crate, so the same core runs on desktop and mobile.

#![cfg_attr(
    test,
    allow(clippy::unwrap_used, clippy::expect_used, clippy::assert_is_empty)
)]

mod account_query;
mod alerts;
pub mod clock;
mod days;
mod digest;
pub mod domain;
pub mod error;
pub mod nexus;
mod queries;
mod service;
mod storage;
mod sync;
#[cfg(test)]
mod tests;
mod validation;

pub use service::StatsService;
pub use sync::{BackfillOutcome, Notice, SyncOutcome};
