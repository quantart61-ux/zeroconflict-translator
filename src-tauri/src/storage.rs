//! `settings.json` persistence (non-sensitive preferences only).

use crate::core::settings::Settings;
use crate::core::usage::UsageCounter;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const APP_DIR_NAME: &str = "ZeroConflictTranslator";
const SETTINGS_FILE: &str = "settings.json";

/// Some editors (old Notepad, PowerShell 5.1) start UTF-8 files with a BOM,
/// which JSON parsers reject. Without this, a hand-edited file would read as
/// corrupt, load as defaults, and be overwritten on the next save.
fn without_bom(b: &[u8]) -> &[u8] {
    b.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(b)
}

#[derive(Debug)]
pub struct SettingsStore {
    dir: PathBuf,
    /// Serializes writers of the shared `settings.json.tmp`.
    write_lock: Mutex<()>,
}

impl SettingsStore {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir, write_lock: Mutex::new(()) }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// True once settings were saved (false on the very first run).
    pub fn exists(&self) -> bool {
        self.dir.join(SETTINGS_FILE).is_file()
    }

    /// Missing or corrupt file => defaults (never crash on bad JSON).
    pub fn load(&self) -> Settings {
        std::fs::read(self.dir.join(SETTINGS_FILE))
            .ok()
            .and_then(|b| serde_json::from_slice::<Settings>(without_bom(&b)).ok())
            .unwrap_or_default()
            .normalized()
    }

    /// Atomic write (temp file + rename).
    pub fn save(&self, s: &Settings) -> std::io::Result<()> {
        let _w = self.write_lock.lock().unwrap_or_else(|e| e.into_inner());
        std::fs::create_dir_all(&self.dir)?;
        let json = serde_json::to_vec_pretty(s).map_err(std::io::Error::other)?;
        let path = self.dir.join(SETTINGS_FILE);
        let tmp = self.dir.join("settings.json.tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, &path).inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp);
        })
    }
}

const USAGE_FILE: &str = "usage.json";

/// `usage.json`: per-day request counts only (no text, no keys). Atomic writes.
#[derive(Debug)]
pub struct UsageStore {
    dir: PathBuf,
    write_lock: Mutex<()>,
}

impl UsageStore {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir, write_lock: Mutex::new(()) }
    }

    pub fn load(&self) -> UsageCounter {
        std::fs::read(self.dir.join(USAGE_FILE))
            .ok()
            .and_then(|b| serde_json::from_slice(without_bom(&b)).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, u: &UsageCounter) -> std::io::Result<()> {
        let _w = self.write_lock.lock().unwrap_or_else(|e| e.into_inner());
        std::fs::create_dir_all(&self.dir)?;
        let json = serde_json::to_vec(u).map_err(std::io::Error::other)?;
        let tmp = self.dir.join("usage.json.tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, self.dir.join(USAGE_FILE)).inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp);
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::lang::Lang;

    #[test]
    fn usage_roundtrip_and_corrupt_fallback() {
        let dir = std::env::temp_dir().join(format!("zc-usage-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = UsageStore::new(dir.clone());
        assert_eq!(store.load(), UsageCounter::default());
        let mut u = UsageCounter::default();
        u.record("gemini", 1_797_700_000);
        store.save(&u).unwrap();
        assert_eq!(store.load(), u);
        std::fs::write(dir.join(USAGE_FILE), b"{oops").unwrap();
        assert_eq!(store.load(), UsageCounter::default());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn roundtrip_and_corrupt_fallback() {
        let dir = std::env::temp_dir().join(format!("zc-settings-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = SettingsStore::new(dir.clone());
        assert_eq!(store.load(), Settings::default().normalized());
        let s = Settings { native_lang: Lang::En, target_lang: Lang::Ko, ..Default::default() }.normalized();
        store.save(&s).unwrap();
        assert_eq!(store.load(), s);
        let raw = std::fs::read_to_string(dir.join("settings.json")).unwrap();
        assert!(!raw.to_lowercase().contains("api_key"));
        // A BOM in front (old Notepad, PowerShell 5.1) must not reset everything.
        let mut bom = b"\xEF\xBB\xBF".to_vec();
        bom.extend_from_slice(raw.as_bytes());
        std::fs::write(dir.join("settings.json"), &bom).unwrap();
        assert_eq!(store.load(), s);
        std::fs::write(dir.join("settings.json"), b"{not json").unwrap();
        assert_eq!(store.load(), Settings::default().normalized());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
