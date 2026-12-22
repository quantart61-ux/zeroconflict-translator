//! Shared runtime state. Everything chat-related lives in RAM only.

use crate::core::anti_loop::AntiLoopGuard;
use crate::core::cache::TranslationCache;
use crate::core::double_copy::DoubleCopyDetector;
use crate::core::health::HealthMonitor;
use crate::core::history::RamHistory;
use crate::core::request_seq::RequestSequencer;
use crate::core::settings::{Connection, Settings};
use crate::core::usage::UsageCounter;
use crate::providers::factory::build_provider;
use crate::providers::{TranslationError, TranslationProvider};
use crate::security::secret_store::SecretStore;
use crate::storage::{SettingsStore, UsageStore};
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
    PinToast,
    Region,
    RegionPick,
    /// Temporary Esc while the region picker is shown.
    RegionClose,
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
    /// Game profile of `prev_foreground` (its own words for the fast tier).
    pub game: Option<&'static ime_core::games::Game>,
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
    /// Ids of double copies and which one is on screen (see `core::toast_track`).
    pub inbound_gate: Mutex<crate::core::toast_track::InboundGate>,
    pub outbound_seq: RequestSequencer,
    /// Translations of copied text in flight, oldest first (at most `MAX_INFLIGHT`).
    pub inbound_tasks: Mutex<Vec<(u64, tauri::async_runtime::JoinHandle<()>)>>,
    /// Read popup position, hover and pin state (see `toast_track`).
    pub toast_track: Mutex<crate::toast_track::TrackState>,
    /// Built providers by connection id.
    pub providers: Mutex<HashMap<String, Arc<dyn TranslationProvider>>>,
    /// Requests per connection per quota day (counts only, persisted).
    pub usage: Mutex<UsageCounter>,
    pub usage_store: UsageStore,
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
        let usage_store = UsageStore::new(settings_store.dir().to_path_buf());
        Self {
            settings: RwLock::new(settings),
            settings_store,
            secrets,
            paused: Arc::new(AtomicBool::new(false)),
            anti_loop: Mutex::new(AntiLoopGuard::default()),
            double_copy: Mutex::new(DoubleCopyDetector::new(window)),
            cache: Mutex::new(TranslationCache::default()),
            history: Mutex::new(RamHistory::default()),
            inbound_gate: Mutex::new(Default::default()),
            outbound_seq: RequestSequencer::default(),
            inbound_tasks: Mutex::new(Vec::new()),
            toast_track: Mutex::new(Default::default()),
            providers: Mutex::new(HashMap::new()),
            usage: Mutex::new(usage_store.load()),
            usage_store,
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

    /// Provider of one connection, built lazily (reads the DPAPI blob once per change).
    pub fn provider_for(&self, conn: &Connection) -> Result<Arc<dyn TranslationProvider>, TranslationError> {
        if let Some(p) = self.providers.guard().get(&conn.id) {
            return Ok(p.clone());
        }
        // Unreadable store (I/O, other user's blob, corrupt) is not "no key".
        let key = if conn.kind.needs_key() {
            self.secrets.get(&conn.id).map_err(|_| TranslationError::SecretStore)?
        } else {
            None
        };
        let p = build_provider(conn, key, self.http.clone())?;
        self.providers.guard().insert(conn.id.clone(), p.clone());
        Ok(p)
    }

    /// Call after a connection's key, model or endpoint changed: its old errors
    /// and cooldowns no longer apply.
    pub fn invalidate_connection(&self, id: &str) {
        self.providers.guard().remove(id);
        self.health.guard().clear_connection(id);
    }

    pub fn has_key(&self, conn: &Connection) -> bool {
        !conn.needs_key() || self.secrets.has(&conn.id)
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
