use serde_json;
use std::fs::File;

use crate::{contact::Contact, contract::save::IStorage, enums::agenda_errors::StorageError};

pub struct JsonStorage {
    file_path: String,
}

impl JsonStorage {
    pub fn new(file_path: String) -> Self {
        Self { file_path }
    }
}

impl IStorage for JsonStorage {
    fn save(&self, data: &[Contact]) -> Result<(), StorageError> {
        let file = File::create(&self.file_path).map_err(|e| StorageError::Io(e.to_string()))?;
        serde_json::to_writer_pretty(file, data).map_err(|e| StorageError::Io(e.to_string()))
    }

    fn load(&self) -> Result<Vec<Contact>, StorageError> {
        let file = match File::open(&self.file_path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(StorageError::NotFound);
            }
            Err(e) => return Err(StorageError::Io(e.to_string())),
        };
        let contacts: Vec<Contact> = match serde_json::from_reader(file) {
            Ok(raw) => raw,
            Err(e) => return Err(StorageError::FormatError(e.to_string())),
        };
        Ok(contacts)
    }
}
