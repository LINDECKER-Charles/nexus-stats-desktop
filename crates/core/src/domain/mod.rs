//! Types shared with the UI. Every type marked `#[ts(export)]` is generated in
//! `src/app/core/ipc/bindings` by `cargo test`, so the front end never redeclares them.

mod account;
mod activity;
mod alert;
mod analytics;
mod analytics_details;
mod mods;
mod profile;
#[cfg(test)]
mod serialization_tests;
mod settings;
mod social;
mod stats;
mod sync;

pub use account::*;
pub use activity::*;
pub use alert::*;
pub use analytics::*;
pub use analytics_details::*;
pub use mods::*;
pub use profile::*;
pub use settings::*;
pub use social::*;
pub use stats::*;
pub use sync::*;
