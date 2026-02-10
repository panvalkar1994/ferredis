use std::{collections::HashMap, time::Instant};

pub struct DB {
    data: HashMap<String, Entry>,
}

#[derive(Clone)]
struct Entry {
    pub value: Value,
    expires_at: Option<Instant>,
}

#[derive(Clone)]
pub enum Value {
    String(String),
    Integer(i64),
    Any,
    // Add more types like List, Set, Hash, etc. as needed
}

const TTL_KEY_NOT_FOUND: i64 = -2;
const TTL_NO_EXPIRE: i64 = -1;

impl DB {
    pub fn new() -> Self {
        DB {
            data: HashMap::new(),
        }
    }

    pub fn get(&mut self, key: &str) -> Option<Value> {
        let expired = match self.data.get(key) {
            Some(entry) => {
                if let Some(expires_at) = entry.expires_at {
                    Instant::now() >= expires_at
                } else {
                    false
                }
            }
            None => return None,
        };
        if expired {
            self.data.remove(key);
            return None;
        }
        Some(self.data.get(key).unwrap().value.clone())
    }

    pub fn insert(&mut self, key: String, value: Value) -> Option<Value> {
        self.data
            .insert(
                key,
                Entry {
                    value,
                    expires_at: None,
                },
            )
            .map(|entry| entry.value)
    }

    pub fn remove(&mut self, key: &str) -> Option<Value> {
        self.data.remove(key).map(|entry| entry.value)
    }

    pub fn contains_key(&mut self, key: &str) -> bool {
        self.get(key).is_some()
    }

    pub fn set_ttl(&mut self, key: &str, ttl_seconds: u64) -> bool {
        if let Some(entry) = self.data.get_mut(key) {
            entry.expires_at = Some(Instant::now() + std::time::Duration::from_secs(ttl_seconds));
            true
        } else {
            false
        }
    }

    pub fn ttl(&mut self, key: &str) -> i64 {
        match self.data.get(key) {
            Some(entry) => {
                if let Some(expires_at) = entry.expires_at {
                    let now = Instant::now();
                    if now >= expires_at {
                        self.data.remove(key);
                        TTL_KEY_NOT_FOUND
                    } else {
                        (expires_at - now).as_secs() as i64
                    }
                } else {
                    TTL_NO_EXPIRE
                }
            }
            None => TTL_KEY_NOT_FOUND,
        }
    }

    pub fn pttl(&mut self, key: &str) -> i64 {
        match self.data.get(key) {
            Some(entry) => {
                if let Some(expires_at) = entry.expires_at {
                    let now = Instant::now();
                    if now >= expires_at {
                        self.data.remove(key);
                        TTL_KEY_NOT_FOUND
                    } else {
                        (expires_at - now).as_millis() as i64
                    }
                } else {
                    TTL_NO_EXPIRE
                }
            }
            None => TTL_KEY_NOT_FOUND,
        }
    }

    pub fn persist(&mut self, key: &str) -> bool {
        if let Some(entry) = self.data.get_mut(key) {
            entry.expires_at = None;
            true
        } else {
            false
        }
    }

    pub fn expire(&mut self, key: &str, ttl_seconds: u64) -> bool {
        self.set_ttl(key, ttl_seconds)
    }

    pub fn pexpire(&mut self, key: &str, ttl_millis: u64) -> bool {
        if let Some(entry) = self.data.get_mut(key) {
            entry.expires_at = Some(Instant::now() + std::time::Duration::from_millis(ttl_millis));
            true
        } else {
            false
        }
    }

    pub fn clean_expired_keys(&mut self) {
        let now = Instant::now();
        let expired_keys: Vec<String> = self
            .data
            .iter()
            .filter_map(|(key, entry)| {
                if let Some(expires_at) = entry.expires_at {
                    if now >= expires_at {
                        Some(key.clone())
                    } else {
                        None
                    }
                } else {
                    None
                }
            })
            .collect();

        for key in expired_keys {
            self.data.remove(&key);
        }
    }
}
