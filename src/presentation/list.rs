use crate::{
    storage::agenda::Agenda,
    use_case::contact::list_contacts::{ListContacts, ListContactsUseCase},
};

pub fn display_list_all_contacts(agenda: &Agenda) {
    let use_case = ListContacts::new(agenda);
    let contacts = use_case.execute();
    if contacts.is_empty() {
        println!("No contacts found");
        return;
    }
    for (index, contact) in contacts.iter().enumerate() {
        println!("\n{} Name: {}", index + 1, contact.name);
    }
}
