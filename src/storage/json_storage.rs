use serde_json;
use std::fs::File;

use crate::contact::Contact;
use crate::storage::save::IStorage;

pub struct JsonStorage {
    file_path: String,
}

impl JsonStorage {
    pub fn new(file_path: String) -> Self {
        Self { file_path }
    }
}

impl IStorage for JsonStorage {
    fn save(&self, data: &[Contact]) -> Result<(), String> {
        let file = File::create(&self.file_path).map_err(|e| e.to_string())?;
        serde_json::to_writer_pretty(file, data).map_err(|e| e.to_string())
    }

    fn load(&self) -> Result<Vec<Contact>, String> {
        let file = File::open(&self.file_path).map_err(|e| e.to_string())?;
        serde_json::from_reader(file).map_err(|e| e.to_string())
    }
}
