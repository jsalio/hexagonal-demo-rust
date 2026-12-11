use crate::contact::Contact;
use crate::enums::agenda_errors::AgendaError;
/// Struct to save contacts
pub struct Agenda {
    /// Vector of contacts
    contactos: Vec<Contact>,
}

pub struct Contact_Query {
    contact: Contact,
    index: usize,
}

impl Agenda {
    /// Create a new agenda struct
    pub fn new() -> Agenda {
        Agenda {
            contactos: Vec::new(),
        }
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
        if let Some(_) = self.get_contact(name) {
            let idx = self.get_idx(name);
            if let Some(value) = idx {
                self.contactos.remove(value);
            }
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
