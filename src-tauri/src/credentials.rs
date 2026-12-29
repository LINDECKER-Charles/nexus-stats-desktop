//! Credential store of the system: Credential Manager on Windows, Keychain on macOS, Secret Service
//! on Linux.

use keyring::{Entry, Error};
use nexus_stats_core::error::{CoreError, CoreResult};
use nexus_stats_core::secrets::{Secret, SecretStore};

/// Limit of Windows, kept everywhere so that an access works on every system or on none.
const MAX_BYTES: usize = 2560;

/// Entries are filed under the identifier of the application: a test build has its own.
pub struct SystemStore {
    service: String,
}

impl SystemStore {
    pub fn for_app(app: &tauri::AppHandle) -> Self {
        Self::new(&app.config().identifier)
    }

    fn new(service: &str) -> Self {
        Self {
            service: service.to_owned(),
        }
    }

    fn entry(&self, name: &str) -> CoreResult<Entry> {
        // `Entry::new` only says that there is no store, not why.
        if let Err(error) = Entry::store_status() {
            return Err(failure(error));
        }
        Entry::new(&self.service, name).map_err(|error| failure(&error))
    }
}

impl SecretStore for SystemStore {
    fn read(&self, name: &str) -> CoreResult<Option<Secret>> {
        // As bytes: Windows would keep a text in UTF-16, which halves what fits.
        match self.entry(name)?.get_secret() {
            Ok(bytes) => String::from_utf8(bytes)
                .map(|text| Some(Secret::new(text)))
                .map_err(|_| refused("a damaged entry")),
            Err(Error::NoEntry) => Ok(None),
            Err(error) => Err(failure(&error)),
        }
    }

    fn write(&self, name: &str, secret: &Secret) -> CoreResult<()> {
        let bytes = secret.expose().as_bytes();
        if bytes.len() > MAX_BYTES {
            return Err(refused("an access that is too long to be kept"));
        }
        self.entry(name)?
            .set_secret(bytes)
            .map_err(|error| failure(&error))
    }

    fn delete(&self, name: &str) -> CoreResult<()> {
        match self.entry(name)?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(error) => Err(failure(&error)),
        }
    }
}

/// Only repeats what the system says: other errors may hold the entry itself.
fn failure(error: &Error) -> CoreError {
    match error {
        Error::NoStorageAccess(cause) => refused(&format!("it cannot be opened, {cause}")),
        Error::PlatformFailure(cause) => refused(&cause.to_string()),
        Error::NoDefaultStore | Error::NotSupportedByStore(_) => {
            refused("this system does not have any")
        }
        _ => refused("unexpected answer"),
    }
}

fn refused(cause: &str) -> CoreError {
    CoreError::System(format!("credential store: {cause}"))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// Never the one of the application.
    const TEST_SERVICE: &str = "io.github.lindecker-charles.nexus-stats.automated-test";
    const NAME: &str = "access/1/round-trip";

    struct Cleanup(SystemStore);

    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = self.0.delete(NAME);
        }
    }

    fn secret(length: usize) -> Secret {
        Secret::new("é".repeat(length / 2))
    }

    #[test]
    fn refuses_what_windows_could_not_keep() {
        let store = SystemStore::new(TEST_SERVICE);
        let error = store.write(NAME, &secret(MAX_BYTES + 2)).unwrap_err();
        assert!(matches!(error, CoreError::System(_)));
        assert!(!error.to_string().contains('é'));
    }

    #[test]
    #[ignore = "writes in the credential store of the system"]
    fn keeps_and_forgets_an_entry() {
        let Cleanup(store) = &Cleanup(SystemStore::new(TEST_SERVICE));
        store.delete(NAME).unwrap();
        assert_eq!(store.read(NAME).unwrap(), None);
        for kept in [secret(10), secret(MAX_BYTES)] {
            store.write(NAME, &kept).unwrap();
            assert_eq!(store.read(NAME).unwrap(), Some(kept));
        }
        store.delete(NAME).unwrap();
        store.delete(NAME).unwrap();
        assert_eq!(store.read(NAME).unwrap(), None);
    }
}
