//! Opens the consent page of a platform in the browser of the user.

use nexus_stats_core::error::{CoreError, CoreResult};
use nexus_stats_core::platforms::Browser;

pub struct SystemBrowser;

impl Browser for SystemBrowser {
    fn open(&self, url: &str) -> CoreResult<()> {
        // The cause is left out: it may repeat the address.
        tauri_plugin_opener::open_url(url, None::<&str>)
            .map_err(|_| CoreError::System("the browser could not be opened".to_owned()))
    }
}
