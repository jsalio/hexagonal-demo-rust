use crate::{
    application::{
        ports::contact_base::ContactRepositoryStore,
        use_cases::contact::search::{SearchContacts, SearchContactsUseCase},
    },
    presentation::cli::user_input::capture_user_input,
};

pub fn find_contact(store: &dyn ContactRepositoryStore) {
    print!("Enter a name (or part of it) to search: ");
    let query = capture_user_input();
    let results = match SearchContacts::new(query.clone(), store).execute() {
        Ok(results) => results,
        Err(err) => {
            println!("{err}");
            return;
        }
    };
    if results.is_empty() {
        println!("No contacts match \"{query}\"");
        return;
    }
    for contact in results {
        println!("{contact}");
    }
}
