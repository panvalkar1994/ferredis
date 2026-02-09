use std::collections::HashMap;

pub struct DB {
    pub data: HashMap<String, Value>,
}

pub enum Value {
    String(String),
    // Add more types like List, Set, Hash, etc. as needed
}

impl DB {
    pub fn new() -> Self {
        DB {
            data: HashMap::new(),
        }
    }
}
