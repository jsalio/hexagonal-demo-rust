use crate::{
    contract::contact_repository::AgendaRespository, presentation::user_input::capture_user_input,
    storage::agenda::Agenda,
};

pub fn find_contact(agenda: &Agenda) {
    print!("Enter a name (or part of it) to search: ");
    let query = capture_user_input();
    let results = agenda.search(&query);
    if results.is_empty() {
        println!("No contacts match \"{query}\"");
        return;
    }
    for contact in results {
        println!("{contact}");
    }
}
