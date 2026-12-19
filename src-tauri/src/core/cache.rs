//! RAM-only LRU translation cache. Nothing is ever written to disk;
//! entries are zeroized on eviction and when the cache is dropped.

use super::lang::Lang;
use lru::LruCache;
use std::num::NonZeroUsize;
use zeroize::Zeroize;

pub const DEFAULT_CAPACITY: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct CacheKey {
    normalized: String,
    target: Lang,
}

impl Drop for CacheKey {
    fn drop(&mut self) {
        self.normalized.zeroize();
    }
}

/// Cached translation value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedTranslation {
    pub translated: String,
    pub detected_source: Option<Lang>,
    pub provider_id: String,
}

impl Drop for CachedTranslation {
    fn drop(&mut self) {
        self.translated.zeroize();
    }
}

/// Normalize for cache lookup: trim, collapse whitespace, lowercase.
pub fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

pub struct TranslationCache {
    inner: LruCache<CacheKey, CachedTranslation>,
}

impl TranslationCache {
    pub fn new(capacity: usize) -> Self {
        let cap = NonZeroUsize::new(capacity.max(1)).expect("capacity >= 1");
        Self { inner: LruCache::new(cap) }
    }

    pub fn get(&mut self, text: &str, target: Lang) -> Option<CachedTranslation> {
        let key = CacheKey { normalized: normalize(text), target };
        self.inner.get(&key).cloned()
    }

    pub fn put(&mut self, text: &str, target: Lang, value: CachedTranslation) {
        let key = CacheKey { normalized: normalize(text), target };
        self.inner.put(key, value);
    }

    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn clear(&mut self) {
        self.inner.clear();
    }
}

impl Default for TranslationCache {
    fn default() -> Self {
        Self::new(DEFAULT_CAPACITY)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn val(s: &str) -> CachedTranslation {
        CachedTranslation { translated: s.into(), detected_source: None, provider_id: "mock".into() }
    }

    #[test]
    fn hit_and_miss() {
        let mut c = TranslationCache::new(4);
        assert!(c.get("ni hao", Lang::Vi).is_none());
        c.put("ni hao", Lang::Vi, val("xin chào"));
        assert_eq!(c.get("  Ni   HAO ", Lang::Vi).unwrap().translated, "xin chào");
        // Different target is a different key.
        assert!(c.get("ni hao", Lang::En).is_none());
    }

    #[test]
    fn evicts_least_recently_used() {
        let mut c = TranslationCache::new(2);
        c.put("a1", Lang::Vi, val("1"));
        c.put("a2", Lang::Vi, val("2"));
        let _ = c.get("a1", Lang::Vi); // a1 is now most recent
        c.put("a3", Lang::Vi, val("3"));
        assert!(c.get("a2", Lang::Vi).is_none());
        assert!(c.get("a1", Lang::Vi).is_some());
        assert!(c.get("a3", Lang::Vi).is_some());
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn no_disk_file_created() {
        // The cache has no persistence API at all; verify the working dir is untouched.
        let dir = std::env::current_dir().unwrap();
        let before = std::fs::read_dir(&dir).unwrap().count();
        {
            let mut c = TranslationCache::new(8);
            for i in 0..20 {
                c.put(&format!("text {i}"), Lang::Vi, val("x"));
            }
            c.clear();
            assert!(c.is_empty());
        }
        let after = std::fs::read_dir(&dir).unwrap().count();
        assert_eq!(before, after);
    }
}
