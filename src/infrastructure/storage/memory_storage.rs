use std::cell::RefCell;

use crate::{
    application::ports::storage::IStorage, domain::contact::Contact, domain::error::StorageError,
};

#[derive(Default)]
pub struct MemoryStorage {
    data: RefCell<Vec<Contact>>,
}

impl IStorage for MemoryStorage {
    fn load(&self) -> Result<Vec<Contact>, StorageError> {
        Ok(self.data.borrow().clone())
    }

    fn save(&self, contacts: &[Contact]) -> Result<(), StorageError> {
        *self.data.borrow_mut() = contacts.to_vec();
        Ok(())
    }
}
