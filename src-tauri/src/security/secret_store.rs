//! BYOK API-key store: one DPAPI-encrypted blob (`secrets.bin`), separate from
//! `settings.json`. Plaintext keys only ever exist briefly in zeroized buffers.

use super::dpapi;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use zeroize::{Zeroize, Zeroizing};

pub const SECRETS_FILE: &str = "secrets.bin";
const MAX_KEY_LEN: usize = 512;
const MIN_KEY_LEN: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretStoreError {
    Io,
    Crypto,
    Corrupt,
    InvalidKey,
}

/// Map provider-id -> key that wipes itself on drop.
struct SecretMap(BTreeMap<String, String>);

impl Drop for SecretMap {
    fn drop(&mut self) {
        for v in self.0.values_mut() {
            v.zeroize();
        }
    }
}

pub struct SecretStore {
    path: PathBuf,
    /// Serializes read-modify-write cycles (and the shared `.tmp` file).
    write_lock: Mutex<()>,
}

/// Validate a pasted key: printable ASCII, no whitespace, sane length.
pub fn validate_key(key: &str) -> Result<&str, SecretStoreError> {
    let k = key.trim();
    let len = k.len();
    if !(MIN_KEY_LEN..=MAX_KEY_LEN).contains(&len) || !k.chars().all(|c| c.is_ascii_graphic()) {
        return Err(SecretStoreError::InvalidKey);
    }
    Ok(k)
}

impl SecretStore {
    pub fn new(dir: &Path) -> Self {
        Self { path: dir.join(SECRETS_FILE), write_lock: Mutex::new(()) }
    }

    fn load(&self) -> Result<SecretMap, SecretStoreError> {
        let bytes = match std::fs::read(&self.path) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(SecretMap(BTreeMap::new())),
            Err(_) => return Err(SecretStoreError::Io),
        };
        let plain = dpapi::unprotect(&bytes).map_err(|_| SecretStoreError::Crypto)?;
        let map: BTreeMap<String, String> =
            serde_json::from_slice(&plain).map_err(|_| SecretStoreError::Corrupt)?;
        Ok(SecretMap(map))
    }

    fn save(&self, map: &SecretMap) -> Result<(), SecretStoreError> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(|_| SecretStoreError::Io)?;
        }
        if map.0.is_empty() {
            return match std::fs::remove_file(&self.path) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(_) => Err(SecretStoreError::Io),
            };
        }
        let plain = Zeroizing::new(serde_json::to_vec(&map.0).map_err(|_| SecretStoreError::Corrupt)?);
        let cipher = dpapi::protect(&plain).map_err(|_| SecretStoreError::Crypto)?;
        let tmp = self.path.with_extension("bin.tmp");
        std::fs::write(&tmp, &cipher).map_err(|_| SecretStoreError::Io)?;
        std::fs::rename(&tmp, &self.path).map_err(|_| {
            let _ = std::fs::remove_file(&tmp);
            SecretStoreError::Io
        })
    }

    pub fn get(&self, provider_id: &str) -> Result<Option<Zeroizing<String>>, SecretStoreError> {
        let map = self.load()?;
        Ok(map.0.get(provider_id).map(|v| Zeroizing::new(v.clone())))
    }

    pub fn has(&self, provider_id: &str) -> bool {
        matches!(self.get(provider_id), Ok(Some(_)))
    }

    /// Ids of all providers with a stored key (a single read + decrypt).
    pub fn present_ids(&self) -> Result<BTreeSet<String>, SecretStoreError> {
        Ok(self.load()?.0.keys().cloned().collect())
    }

    /// Load for a read-modify-write. Only an undecryptable/corrupt blob (e.g. copied
    /// from another Windows user) is replaced; an I/O error (file locked by AV or
    /// backup) aborts, so the other stored keys are never wiped by accident.
    fn load_for_update(&self) -> Result<SecretMap, SecretStoreError> {
        match self.load() {
            Ok(map) => Ok(map),
            Err(SecretStoreError::Crypto | SecretStoreError::Corrupt) => Ok(SecretMap(BTreeMap::new())),
            Err(e) => Err(e),
        }
    }

    pub fn set(&self, provider_id: &str, key: &str) -> Result<(), SecretStoreError> {
        let key = validate_key(key)?;
        let _w = self.write_lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut map = self.load_for_update()?;
        if let Some(mut old) = map.0.insert(provider_id.to_string(), key.to_string()) {
            old.zeroize();
        }
        self.save(&map)
    }

    pub fn remove(&self, provider_id: &str) -> Result<(), SecretStoreError> {
        let _w = self.write_lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut map = self.load_for_update()?;
        if let Some(mut old) = map.0.remove(provider_id) {
            old.zeroize();
        }
        self.save(&map)
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("zc-secret-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn set_get_remove_and_no_plaintext_on_disk() {
        let dir = temp_dir("roundtrip");
        let store = SecretStore::new(&dir);
        assert!(store.get("gemini").unwrap().is_none());
        let key = "AIzaTEST-not-a-real-key-000000000000";
        store.set("gemini", &format!("  {key}  ")).unwrap();
        assert_eq!(store.get("gemini").unwrap().unwrap().as_str(), key);
        assert!(store.has("gemini"));
        assert!(!store.has("deepl"));

        let raw = std::fs::read(dir.join(SECRETS_FILE)).unwrap();
        assert!(!raw.windows(key.len()).any(|w| w == key.as_bytes()));
        assert!(!raw.windows(6).any(|w| w == b"gemini"));

        store.remove("gemini").unwrap();
        assert!(store.get("gemini").unwrap().is_none());
        assert!(!dir.join(SECRETS_FILE).exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn rejects_invalid_keys() {
        let dir = temp_dir("invalid");
        let store = SecretStore::new(&dir);
        assert_eq!(store.set("gemini", "short"), Err(SecretStoreError::InvalidKey));
        assert_eq!(store.set("gemini", "has space inside key"), Err(SecretStoreError::InvalidKey));
        assert_eq!(store.set("gemini", "khóa-tiếng-việt-123"), Err(SecretStoreError::InvalidKey));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn io_error_never_wipes_other_keys() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = temp_dir("locked");
        let store = SecretStore::new(&dir);
        store.set("gemini", "AIzaTEST-not-a-real-key-000000000000").unwrap();
        {
            // Exclusive handle (share mode 0) = what an AV scanner/backup may hold.
            let _lock = std::fs::OpenOptions::new()
                .read(true)
                .share_mode(0)
                .open(dir.join(SECRETS_FILE))
                .unwrap();
            assert_eq!(store.set("deepl", "abcdefgh-1234:fx"), Err(SecretStoreError::Io));
            assert_eq!(store.remove("deepl"), Err(SecretStoreError::Io));
        }
        assert!(store.has("gemini"));
        assert_eq!(store.present_ids().unwrap().into_iter().collect::<Vec<_>>(), ["gemini"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn corrupt_blob_is_reported_then_replaced() {
        let dir = temp_dir("corrupt");
        std::fs::write(dir.join(SECRETS_FILE), b"not dpapi").unwrap();
        let store = SecretStore::new(&dir);
        assert_eq!(store.get("gemini").unwrap_err(), SecretStoreError::Crypto);
        store.set("deepl", "abcdefgh-1234:fx").unwrap();
        assert!(store.has("deepl"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
