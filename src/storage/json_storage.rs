use serde_json;
use std::fs::{self, File};

use crate::{contact::Contact, contract::save::IStorage, enums::agenda_errors::StorageError};

pub struct JsonStorage {
    file_path: String,
}

impl JsonStorage {
    pub fn new(file_path: String) -> Self {
        Self { file_path }
    }
}

fn io_error(error: std::io::Error) -> StorageError {
    StorageError::Io(error.to_string())
}

/// Writes `data` to `path` and forces it to disk before returning.
fn write_to_file(path: &str, data: &[Contact]) -> Result<(), StorageError> {
    let mut file = File::create(path).map_err(io_error)?;
    serde_json::to_writer_pretty(&mut file, data).map_err(|e| StorageError::Io(e.to_string()))?;
    file.sync_all().map_err(io_error)
}

impl IStorage for JsonStorage {
    fn save(&self, data: &[Contact]) -> Result<(), StorageError> {
        // let file = File::create(&self.file_path).map_err(|e| StorageError::Io(e.to_string()))?;
        // serde_json::to_writer_pretty(file, data).map_err(|e| StorageError::Io(e.to_string()))
        let tmp_path = format!("{}.tmp", self.file_path);
        let result = write_to_file(&tmp_path, data)
            .and_then(|_| fs::rename(&tmp_path, &self.file_path).map_err(io_error));
        if result.is_err() {
            let _ = fs::remove_file(&tmp_path);
        }
        result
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
