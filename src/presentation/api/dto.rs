use crate::domain::contact::Contact;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct ContactRequest {
    pub name: String,
    pub phone_number: String,
    pub email: String,
}

#[derive(Serialize, Deserialize)]
pub struct ContactResponse {
    pub name: String,
    pub phone_number: String,
    pub email: String,
}

pub struct FindByNameRequest {
    pub name: String,
}

impl From<ContactRequest> for Contact {
    fn from(contact: ContactRequest) -> Self {
        Self {
            name: contact.name,
            phone_number: contact.phone_number,
            email: contact.email,
        }
    }
}

impl From<Contact> for ContactResponse {
    fn from(contact: Contact) -> Self {
        Self {
            name: contact.name,
            phone_number: contact.phone_number,
            email: contact.email,
        }
    }
}
