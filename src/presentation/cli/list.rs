use crate::application::{
    ports::contact_base::ContactRepositoryStore,
    use_cases::contact::list::{ListContacts, ListContactsUseCase},
};

pub fn display_list_all_contacts(store: &dyn ContactRepositoryStore) {
    let use_case = ListContacts::new(store);
    let contacts = match use_case.execute() {
        Ok(contacts) => contacts,
        Err(err) => {
            println!("{err}");
            return;
        }
    };
    if contacts.is_empty() {
        println!("No contacts found");
        return;
    }
    for (index, contact) in contacts.iter().enumerate() {
        println!("\n{} Name: {}", index + 1, contact.name);
    }
}
