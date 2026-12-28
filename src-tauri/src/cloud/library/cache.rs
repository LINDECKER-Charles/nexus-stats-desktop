//! Persist the last common ancestor under a device-specific authenticated key.
//! Credentials never enter the database, and a new pairing cannot read an old cache.
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{Entry, Failure, Result, digest};
use nexus_stats_core::MAX_SNAPSHOT_BYTES;
use ring::{
    aead, hkdf,
    rand::{SecureRandom, SystemRandom},
};

pub(super) struct Cache {
    root: PathBuf,
    key: aead::LessSafeKey,
}

impl Cache {
    pub fn new(parent: &Path, token: &str) -> Result<Self> {
        let root = parent.join("sync-ancestors-v1");
        fs::create_dir_all(&root).map_err(|_| Failure::Offline)?;
        let salt = hkdf::Salt::new(hkdf::HKDF_SHA256, b"Nexus Stats Desktop cloud cache v1");
        let prk = salt.extract(token.as_bytes());
        let okm = prk
            .expand(&[b"ancestor"], &aead::AES_256_GCM)
            .map_err(|_| Failure::Offline)?;
        let key = aead::LessSafeKey::new(okm.into());
        Ok(Self { root, key })
    }

    fn name(entry: &Entry) -> String {
        let text = format!(
            "{}/{}/{}",
            entry.member,
            entry.scope.path(),
            entry.external_id
        );
        format!("{}.bin", digest(text.as_bytes()))
    }

    pub fn load(&self, entry: &Entry) -> Option<Vec<u8>> {
        let name = Self::name(entry);
        let path = self.root.join(&name);
        let meta = fs::symlink_metadata(&path).ok()?;
        if !meta.is_file() || meta.len() > (MAX_SNAPSHOT_BYTES as u64) + 28 || meta.len() < 28 {
            return None;
        }
        let mut bytes = fs::read(path).ok()?;
        let (prefix, data) = bytes.split_at_mut_checked(12)?;
        let nonce = aead::Nonce::try_assume_unique_for_key(prefix).ok()?;
        let plain = self
            .key
            .open_in_place(nonce, aead::Aad::from(name.as_bytes()), data)
            .ok()?;
        Some(plain.to_vec())
    }

    pub fn save(&self, entry: &Entry, mut data: Vec<u8>) -> Result<()> {
        let name = Self::name(entry);
        let mut prefix = [0; 12];
        SystemRandom::new()
            .fill(&mut prefix)
            .map_err(|_| Failure::Offline)?;
        let nonce = aead::Nonce::assume_unique_for_key(prefix);
        self.key
            .seal_in_place_append_tag(nonce, aead::Aad::from(name.as_bytes()), &mut data)
            .map_err(|_| Failure::Offline)?;
        let mut file = tempfile::NamedTempFile::new_in(&self.root).map_err(|_| Failure::Offline)?;
        file.write_all(&prefix)
            .and_then(|()| file.write_all(&data))
            .map_err(|_| Failure::Offline)?;
        file.persist(self.root.join(&name))
            .map_err(|_| Failure::Offline)?;
        Ok(())
    }

    pub fn prune(root: &Path, entries: &[Entry]) {
        let Ok(files) = fs::read_dir(root.join("sync-ancestors-v1")) else {
            return;
        };
        let keep: Vec<_> = entries.iter().map(Self::name).collect();
        for f in files.flatten() {
            let name = f.file_name();
            let Some(name) = name.to_str() else { continue };
            if name.len() != 68
                || !Path::new(name)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("bin"))
                || !name.as_bytes()[..64].iter().all(u8::is_ascii_hexdigit)
            {
                continue;
            }
            let age = f
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|m| m.elapsed().ok());
            if !keep.iter().any(|k| k == name) || age.is_some_and(|a| a > Duration::from_hours(720))
            {
                let _ = fs::remove_file(f.path());
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::cloud::library::Scope;
    #[test]
    fn only_the_paired_device_can_recover_its_ancestor() {
        let folder = tempfile::tempdir().unwrap();
        let entry = Entry {
            member: 1,
            scope: Scope::Youtube,
            external_id: "test".into(),
            revision: 1,
            digest: String::new(),
        };
        let cache = Cache::new(folder.path(), "integration-device")
            .ok()
            .unwrap();
        let raw = b"private example".to_vec();
        assert!(cache.save(&entry, raw.clone()).is_ok());
        assert_eq!(cache.load(&entry), Some(raw));
        let other = Cache::new(folder.path(), "different-device").ok().unwrap();
        assert!(other.load(&entry).is_none());
        Cache::prune(folder.path(), &[]);
        assert!(cache.load(&entry).is_none());
    }
}
