use crate::application::ports::agenda_repository::AgendaRespository;
use crate::application::ports::storage::IStorage;
use crate::domain::contact::Contact;
use crate::domain::error::AgendaError::{self};
use crate::domain::error::StorageError;

/// Struct to save contacts
pub struct Agenda {
    /// Vector of contacts
    contactos: Vec<Contact>,
    storage: Box<dyn IStorage>,
}

impl Agenda {
    /// Create a new agenda struct
    pub fn new(storage: Box<dyn IStorage>) -> Result<Agenda, StorageError> {
        let contactos = match storage.load() {
            Ok(contacts) => contacts,
            Err(StorageError::NotFound) => Vec::new(),
            Err(e) => return Err(e),
        };
        Ok(Agenda { contactos, storage })
    }
}

/// Helper used only by tests to inspect a stored contact. Not part of the repository contract.
#[cfg(test)]
impl Agenda {
    pub fn get_contact(&self, name: &str) -> Option<&Contact> {
        self.contactos.iter().find(|contact| contact.name == name)
    }
}

impl AgendaRespository for Agenda {
    /// Add new contact to agenda
    fn add_contact(&mut self, contact: Contact) -> Result<(), AgendaError> {
        // if self
        //     .contactos
        //     .iter()
        //     .any(|current| current.name == contact.name)
        // {
        //     return Err(AgendaError::AlreadyExists);
        // }
        let mut updated = self.contactos.clone();
        updated.push(contact);
        self.storage.save(&updated)?;
        self.contactos = updated;
        Ok(())
    }

    /// Returns all contacts
    fn contacts(&self) -> &[Contact] {
        &self.contactos
    }

    /// Edit contact
    fn edit(&mut self, name: &str, updated: Contact) -> Result<(), AgendaError> {
        let idx = self.get_idx(name).ok_or(AgendaError::NotFound)?;
        if name != updated.name {
            return Err(AgendaError::IncorrectData);
        }
        let mut new_list = self.contactos.clone();
        new_list[idx] = updated;
        self.storage.save(&new_list)?;
        self.contactos = new_list;
        Ok(())
    }

    fn get_idx(&self, name: &str) -> Option<usize> {
        self.contactos
            .iter()
            .position(|contact| contact.name == name)
    }

    fn remove_contact(&mut self, name: &str) -> Result<(), AgendaError> {
        if let Some(idx) = self.get_idx(name) {
            let mut updated = self.contactos.clone();
            updated.remove(idx);
            self.storage.save(&updated)?;
            self.contactos = updated;
            Ok(())
        } else {
            Err(AgendaError::NotFound)
        }
    }

    /// Get total contacts
    fn count(&self) -> usize {
        self.contactos.len()
    }

    /// Search contacts whose name contains `query` (case-insensitive).
    /// Returns independent copies, so the results stay valid if the agenda changes.
    fn search(&self, query: &str) -> Vec<Contact> {
        let query = query.to_lowercase();
        self.contactos
            .iter()
            .filter(|contact| contact.name.to_lowercase().contains(&query))
            .cloned()
            .collect()
    }

    fn exists(&self, name: &str) -> bool {
        self.contactos.iter().any(|contact| contact.name == name)
    }
}
