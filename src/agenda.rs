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
    pub fn edit(&mut self, name: String, updated: Contact) -> Result<(), AgendaError> {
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

    pub fn count(&self) -> usize {
        self.contactos.len()
    }
}
