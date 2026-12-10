use crate::contact::Contact;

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
    pub fn add_contact(&mut self, contact: Contact) {
        self.contactos.push(contact);
    }

    /// Show all contacts
    pub fn show_contact_list(&self) {
        for contact in &self.contactos {
            println!("{}", contact);
        }
    }

    /// Edit contact
    pub fn edit(&mut self, name: String, updated: Contact) -> Result<(), String> {
        if let Some(existing) = self
            .contactos
            .iter_mut()
            .find(|iter_contact| iter_contact.name == name)
        {
            *existing = updated;
            Ok(())
        } else {
            Err(String::from("Contacto no encontrado"))
        }
    }
}
