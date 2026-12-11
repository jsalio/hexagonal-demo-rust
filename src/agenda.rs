use std::option;

use crate::contact::Contact;
use crate::enums::agenda_errors::AgendaError;
/// Struct to save contacts
pub struct Agenda {
    /// Vector of contacts
    contactos: Vec<Contact>,
}

impl Agenda {
    /// Create a new agenda struct
    pub fn new() -> Agenda {
        Agenda::from_data_source(None)
    }

    pub fn from_data_source(from_source: option::Option<Vec<Contact>>) -> Agenda {
        let contactos = match from_source {
            Some(source) => source,
            None => Vec::new(),
        };
        Agenda { contactos }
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
        Ok(())
    }

    /// Show all contacts
    pub fn show_contact_list(&self) {
        for contact in &self.contactos {
            println!("{}", contact);
        }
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

    pub fn raw(&self) -> Vec<Contact> {
        self.contactos.clone()
    }
}
