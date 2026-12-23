use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Entries stay valid for `ttl` after they are stored.
pub struct Cache {
    ttl: Duration,
    entries: HashMap<String, (Instant, String)>,
}

impl Cache {
    pub fn new(ttl: Duration) -> Self {
        Self { ttl, entries: HashMap::new() }
    }

    pub fn put(&mut self, key: &str, value: &str, now: Instant) {
        self.entries.insert(key.to_owned(), (now, value.to_owned()));
    }

    pub fn get(&self, key: &str, now: Instant) -> Option<&str> {
        let (stored, value) = self.entries.get(key)?;
        (now.duration_since(*stored) < self.ttl).then_some(value.as_str())
    }

    /// Drop the entries that have expired.
    pub fn evict(&mut self, now: Instant) {
        let ttl = self.ttl;
        self.entries.retain(|_, (stored, _)| now.duration_since(*stored) >= ttl);
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
