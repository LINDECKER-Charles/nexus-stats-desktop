//! Posts under the mods, typed by the user.

use std::sync::Arc;

use super::StatsService;
use crate::domain::ModPostsReading;
use crate::error::{CoreError, CoreResult};
use crate::storage::{mods, posts};
use crate::validation;

impl StatsService {
    /// All or nothing, for the current day.
    pub async fn record_mod_posts(&self, readings: Vec<ModPostsReading>) -> CoreResult<()> {
        for reading in &readings {
            validation::typed_count(reading.posts)?;
        }
        let clock = Arc::clone(&self.clock);
        self.write_tracked(move |tx| {
            for ModPostsReading { mod_uid, posts } in &readings {
                if mods::reference(tx, mod_uid)?.is_none() {
                    return Err(CoreError::ModNotFound(mod_uid.clone()));
                }
                posts::record(tx, mod_uid, clock.today(), *posts)?;
            }
            Ok(())
        })
        .await
    }
}
