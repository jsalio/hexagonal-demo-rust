use std::cell::RefCell;

use crate::{contact::Contact, storage::save::IStorage};

#[derive(Default)]
pub struct MemoryStorage {
    data: RefCell<Vec<Contact>>,
}

impl IStorage for MemoryStorage {
    fn load(&self) -> Result<Vec<Contact>, String> {
        Ok(self.data.borrow().clone())
    }

    fn save(&self, contacts: &[Contact]) -> Option<()> {
        *self.data.borrow_mut() = contacts.to_vec();
        None
    }
}
