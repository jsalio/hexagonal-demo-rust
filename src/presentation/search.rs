use crate::{
    application::use_cases::contact::search::{SearchContacts, SearchContactsUseCase},
    infrastructure::repository::agenda::Agenda,
    presentation::user_input::capture_user_input,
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
