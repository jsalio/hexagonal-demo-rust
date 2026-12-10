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
    pub fn edit(&mut self, contact: Contact) -> Result<(), String> {
        for c_contact in self.contactos.iter_mut() {
            if c_contact.name == contact.name {
                c_contact.phone_number = contact.phone_number;
                c_contact.email = contact.email;
                return Ok(());
            }
        }
        Err(String::from("Contacto no encontrado"))
    }
}
