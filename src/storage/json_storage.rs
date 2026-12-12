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
    fn save(&self, data: &Vec<Contact>) -> Option<()> {
        let file = File::create(&self.file_path)
            .map_err(|e| e.to_string())
            .unwrap();
        let saved = serde_json::to_writer_pretty(file, data);
        match saved {
            Ok(_) => None,
            Err(_) => Some(()),
        }
    }

    fn load(&self) -> Result<Vec<Contact>, String> {
        let file = File::open(&self.file_path).map_err(|e| e.to_string())?;
        serde_json::from_reader(file).map_err(|e| e.to_string())
    }
}
