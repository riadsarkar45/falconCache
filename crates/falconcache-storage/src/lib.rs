use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

pub struct Storage {
    data: HashMap<String, String>,
}

pub type SharedStorage = Arc<RwLock<Storage>>;

impl Storage {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }

    pub fn shared() -> SharedStorage {
        Arc::new(RwLock::new(Self::new()))
    }

    pub fn set(&mut self, key: String, value: String) {
        self.data.insert(key, value);
    }

    pub fn get(&self, key: &str) -> Option<&String> {
        self.data.get(key)
    }

    pub fn delete(&mut self, key: &str) -> bool {
        self.data.remove(key).is_some()
    }

    
}
