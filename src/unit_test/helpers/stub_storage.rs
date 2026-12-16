use std::sync::{Arc, Mutex};

use crate::application::ports::storage::IStorage;
use crate::domain::contact::Contact;
use crate::domain::error::StorageError;

/// Configurable test double for `IStorage`.
#[derive(Default)]
pub struct StubStorage {
    /// Contacts returned by `load` when `load_error` is `None`.
    pub initial: Vec<Contact>,
    pub load_error: Option<StorageError>,
    pub save_error: Option<StorageError>,
    /// Every list received by a successful `save` (shared so tests can inspect it).
    pub saved: Arc<Mutex<Vec<Vec<Contact>>>>, //Mutex<RefCell<Vec<Vec<Contact>>>>,
}

impl IStorage for StubStorage {
    fn load(&self) -> Result<Vec<Contact>, StorageError> {
        match &self.load_error {
            Some(error) => Err(error.clone()),
            None => Ok(self.initial.clone()),
        }
    }

    fn save(&self, contacts: &[Contact]) -> Result<(), StorageError> {
        if let Some(error) = &self.save_error {
            return Err(error.clone());
        }
        self.saved.lock().unwrap().push(contacts.to_vec());
        Ok(())
    }
}
