//! Types shared with the UI. Every type marked `#[ts(export)]` is generated in
//! `src/app/core/ipc/bindings` by `cargo test`, so the front end never redeclares them.

mod account;
mod activity;
mod alert;
mod analytics;
mod analytics_details;
mod mods;
mod platform_days;
mod posts;
mod profile;
#[cfg(test)]
mod serialization_tests;
mod settings;
mod stats;
mod sync;
mod video_analytics;
mod videos;

pub use account::*;
pub use activity::*;
pub use alert::*;
pub use analytics::*;
pub use analytics_details::*;
pub use mods::*;
pub use platform_days::*;
pub use posts::*;
pub use profile::*;
pub use settings::*;
pub use stats::*;
pub use sync::*;
pub use video_analytics::*;
pub use videos::*;
