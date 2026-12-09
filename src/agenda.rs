use crate::contact::Contact;

pub struct Agenda {
    contactos: Vec<Contact>,
}

impl Agenda {
    pub fn new() -> Agenda {
        Agenda {
            contactos: Vec::new(),
        }
    }

    pub fn add_contact(&mut self, contact: Contact) {
        self.contactos.push(contact);
    }

    pub fn show_contact_list(&self) {
        for contact in &self.contactos {
            println!("{}", contact);
        }
    }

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
