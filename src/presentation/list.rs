use crate::{contract::contact_repository::AgendaRespository, storage::agenda::Agenda};

pub fn display_list_all_contacts(agenda: &Agenda) {
    let contacts = agenda.contacts();
    if contacts.is_empty() {
        println!("No contacts found");
        return;
    }
    for (index, contact) in contacts.iter().enumerate() {
        println!("\n{} Name: {}", index + 1, contact.name);
    }
}
