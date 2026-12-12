use crate::contact::Contact;
use crate::contract::save::IStorage;
use crate::enums::agenda_errors::AgendaError::{self};
use crate::enums::agenda_errors::StorageError;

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

    /// Add new contact to agenda
    pub fn add_contact(&mut self, contact: Contact) -> Result<(), AgendaError> {
        if self
            .contactos
            .iter()
            .any(|current| current.name == contact.name)
        {
            return Err(AgendaError::AlreadyExists);
        }
        self.contactos.push(contact);
        let _ = self.storage.save(&self.contactos);
        Ok(())
    }

    /// Show all contacts
    pub fn show_contact_list(&self) -> &Vec<Contact> {
        &self.contactos
    }

    /// Edit contact
    pub fn edit(&mut self, name: &str, updated: Contact) -> Result<(), AgendaError> {
        if let Some(existing) = self
            .contactos
            .iter_mut()
            .find(|iter_contact| iter_contact.name == name)
        {
            if existing.name != updated.name {
                return Err(AgendaError::IncorrectData);
            }
            *existing = updated;
            let _ = self.storage.save(&self.contactos);
            Ok(())
        } else {
            Err(AgendaError::NotFound)
        }
    }

    fn get_idx(&self, name: &str) -> Option<usize> {
        self.contactos
            .iter()
            .position(|contact| contact.name == name)
    }

    pub fn remove_contact(&mut self, name: &str) -> Result<(), AgendaError> {
        if let Some(idx) = self.get_idx(name) {
            self.contactos.remove(idx);
            let _ = self.storage.save(&self.contactos);
            Ok(())
        } else {
            Err(AgendaError::NotFound)
        }
    }

    /// Get contact by name
    pub fn get_contact(&self, name: &str) -> Option<&Contact> {
        self.contactos.iter().find(|contact| contact.name == name)
    }

    /// Get total contacts
    pub fn count(&self) -> usize {
        self.contactos.len()
    }
}
