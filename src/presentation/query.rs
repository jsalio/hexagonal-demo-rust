use crate::{
    presentation::user_input::capture_user_input,
    storage::agenda::Agenda,
    use_case::contact::search_contacts::{SearchContacts, SearchContactsUseCase},
};

pub fn find_contact(agenda: &Agenda) {
    print!("Enter a name (or part of it) to search: ");
    let query = capture_user_input();
    let results = SearchContacts::new(query.clone(), agenda).execute();
    if results.is_empty() {
        println!("No contacts match \"{query}\"");
        return;
    }
    for contact in results {
        println!("{contact}");
    }
}
