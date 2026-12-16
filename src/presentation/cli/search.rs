use crate::{
    application::{
        ports::agenda_repository::AgendaRespository,
        use_cases::contact::search::{SearchContacts, SearchContactsUseCase},
    },
    presentation::cli::user_input::capture_user_input,
};

pub fn find_contact(agenda: &dyn AgendaRespository) {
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
