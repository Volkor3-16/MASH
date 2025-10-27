use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

// Cache entry with TTL
#[derive(Debug)]
struct CachedEntry<T> {
    value: T,
    created_at: Instant,
    ttl: Duration,
}

impl<T> CachedEntry<T> {
    fn new(value: T, ttl: Duration) -> Self {
        Self {
            value,
            created_at: Instant::now(),
            ttl,
        }
    }

    fn is_expired(&self) -> bool {
        self.created_at.elapsed() > self.ttl
    }
}

/// Generic cache manager for all API requests with TTL support
pub struct GenericCache {
    caches: Mutex<HashMap<String, Arc<Mutex<CachedEntry<Vec<u8>>>>>>,
    ttl_config: HashMap<String, Duration>,
}

impl GenericCache {
    pub fn new() -> Self {
        Self {
            caches: Mutex::new(HashMap::new()),
            ttl_config: HashMap::new(),
        }
    }

    /// Set TTL configuration for a specific cache key
    pub fn set_ttl(&mut self, key: &str, ttl: Duration) {
        self.ttl_config.insert(key.to_string(), ttl);
    }

    /// Get cached data if available and not expired
    pub fn get_cached<T>(&self, key: &str) -> Option<T>
    where
        T: serde::de::DeserializeOwned,
    {
        let caches = self.caches.lock().unwrap();
        if let Some(cache_entry) = caches.get(key) {
            let cache = cache_entry.lock().unwrap();
            if !cache.is_expired() {
                // Return deserialized data
                return Some(serde_json::from_slice(&cache.value).unwrap());
            }
        }
        None
    }

    /// Store data in cache with TTL
    pub fn set_cached<T>(&self, key: &str, value: T) -> Result<(), Box<dyn std::error::Error>>
    where
        T: serde::Serialize,
    {
        let serialized = serde_json::to_vec(&value)?;
        let ttl = self
            .ttl_config
            .get(key)
            .cloned()
            .unwrap_or(Duration::from_secs(30));

        let mut caches = self.caches.lock().unwrap();
        caches.insert(
            key.to_string(),
            Arc::new(Mutex::new(CachedEntry::new(serialized, ttl))),
        );

        Ok(())
    }
}
