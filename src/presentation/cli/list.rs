use crate::application::{
    ports::agenda_repository::AgendaRespository,
    use_cases::contact::list::{ListContacts, ListContactsUseCase},
};

pub fn display_list_all_contacts(agenda: &dyn AgendaRespository) {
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
