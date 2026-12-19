//! Shared runtime state. Everything chat-related lives in RAM only.

use crate::core::anti_loop::AntiLoopGuard;
use crate::core::cache::TranslationCache;
use crate::core::double_copy::DoubleCopyDetector;
use crate::core::health::HealthMonitor;
use crate::core::history::RamHistory;
use crate::core::request_seq::RequestSequencer;
use crate::core::settings::Settings;
use crate::providers::factory::build_provider;
use crate::providers::{TranslationError, TranslationProvider};
use crate::security::secret_store::SecretStore;
use crate::storage::SettingsStore;
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::time::Duration;
use zeroize::Zeroize;

/// Poison-tolerant locking: a panic elsewhere must not brick the app.
pub trait LockExt<T> {
    fn guard(&self) -> MutexGuard<'_, T>;
}
impl<T> LockExt<T> for Mutex<T> {
    fn guard(&self) -> MutexGuard<'_, T> {
        self.lock().unwrap_or_else(|e| e.into_inner())
    }
}
pub trait RwExt<T> {
    fn read_safe(&self) -> RwLockReadGuard<'_, T>;
    fn write_safe(&self) -> RwLockWriteGuard<'_, T>;
}
impl<T> RwExt<T> for RwLock<T> {
    fn read_safe(&self) -> RwLockReadGuard<'_, T> {
        self.read().unwrap_or_else(|e| e.into_inner())
    }
    fn write_safe(&self) -> RwLockWriteGuard<'_, T> {
        self.write().unwrap_or_else(|e| e.into_inner())
    }
}

/// Hotkey actions bound to registered shortcut ids.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyAction {
    QuickInput,
    TogglePause,
}

/// Quick-Input session data (RAM only).
#[derive(Debug, Default)]
pub struct QuickInputSession {
    pub open: bool,
    /// Incremented on every open. The webview echoes it back on finish/cancel, so
    /// a late call from a previous session can never close or overwrite a new one.
    pub session: u64,
    /// Foreground window captured right before the bar opened.
    pub prev_foreground: isize,
    /// Unsent draft preserved on Esc.
    pub draft: String,
}

impl Drop for QuickInputSession {
    fn drop(&mut self) {
        self.draft.zeroize();
    }
}

pub struct AppState {
    pub settings: RwLock<Settings>,
    pub settings_store: SettingsStore,
    pub secrets: SecretStore,
    pub paused: Arc<AtomicBool>,
    pub anti_loop: Mutex<AntiLoopGuard>,
    pub double_copy: Mutex<DoubleCopyDetector>,
    pub cache: Mutex<TranslationCache>,
    pub history: Mutex<RamHistory>,
    pub inbound_seq: RequestSequencer,
    pub outbound_seq: RequestSequencer,
    pub inbound_task: Mutex<Option<tauri::async_runtime::JoinHandle<()>>>,
    pub provider: Mutex<Option<Arc<dyn TranslationProvider>>>,
    pub http: reqwest::Client,
    pub quick_input: Mutex<QuickInputSession>,
    pub hotkeys: Mutex<HashMap<u32, HotkeyAction>>,
    pub hotkey_report: Mutex<crate::hotkeys::HotkeyReport>,
    pub toast_seq: RequestSequencer,
    pub health: Mutex<HealthMonitor>,
}

impl AppState {
    pub fn new(settings: Settings, settings_store: SettingsStore, secrets: SecretStore, http: reqwest::Client) -> Self {
        let window = Duration::from_millis(settings.double_copy_window_ms);
        Self {
            settings: RwLock::new(settings),
            settings_store,
            secrets,
            paused: Arc::new(AtomicBool::new(false)),
            anti_loop: Mutex::new(AntiLoopGuard::default()),
            double_copy: Mutex::new(DoubleCopyDetector::new(window)),
            cache: Mutex::new(TranslationCache::default()),
            history: Mutex::new(RamHistory::default()),
            inbound_seq: RequestSequencer::default(),
            outbound_seq: RequestSequencer::default(),
            inbound_task: Mutex::new(None),
            provider: Mutex::new(None),
            http,
            quick_input: Mutex::new(QuickInputSession::default()),
            hotkeys: Mutex::new(HashMap::new()),
            hotkey_report: Mutex::new(Default::default()),
            toast_seq: RequestSequencer::default(),
            health: Mutex::new(HealthMonitor::default()),
        }
    }

    pub fn settings_snapshot(&self) -> Settings {
        self.settings.read_safe().clone()
    }

    /// Active provider, built lazily (reads the DPAPI blob once per change).
    pub fn provider(&self) -> Result<Arc<dyn TranslationProvider>, TranslationError> {
        let mut slot = self.provider.guard();
        if let Some(p) = slot.as_ref() {
            return Ok(p.clone());
        }
        let s = self.settings_snapshot();
        let key = if s.active_provider.needs_key() {
            // Unreadable store (I/O, other user's blob, corrupt) is not "no key".
            self.secrets.get(s.active_provider.id()).map_err(|_| TranslationError::SecretStore)?
        } else {
            None
        };
        let p = build_provider(s.active_provider, &s.provider_models, key, self.http.clone())?;
        *slot = Some(p.clone());
        Ok(p)
    }

    /// Call after settings or keys change. Errors and cooldowns of the previous
    /// key/provider no longer apply.
    pub fn invalidate_provider(&self) {
        *self.provider.guard() = None;
        self.health.guard().clear_errors();
    }

    /// Wipe all RAM chat data (cache, history, draft).
    pub fn clear_ram_data(&self) {
        self.cache.guard().clear();
        self.history.guard().clear();
        self.quick_input.guard().draft.zeroize();
    }
}

/// Error log policy: timestamp + error code + provider ONLY (never text or keys),
/// and only to stderr in debug builds. Nothing is ever written to disk.
pub fn log_error(code: &str, provider: &str) {
    #[cfg(debug_assertions)]
    {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        eprintln!("[{ts}] error={code} provider={provider}");
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = (code, provider);
    }
}
