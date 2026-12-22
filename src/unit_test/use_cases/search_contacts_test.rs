use crate::application::use_cases::contact::search::{SearchContacts, SearchContactsUseCase};
use crate::domain::contact::Contact;
use crate::domain::error::AgendaError;
use crate::unit_test::helpers::stub_storage::StubStorage;

fn contact(name: &str) -> Contact {
    Contact::new(name.into(), "111".into(), format!("{name}@mail.com"))
}

fn agenda_with(names: &[&str]) -> StubStorage {
    StubStorage {
        contacts: names.iter().map(|name| contact(name)).collect(),
        ..Default::default()
    }
}

fn search(stub: &StubStorage, query: &str) -> Result<Vec<Contact>, AgendaError> {
    SearchContacts::new(query.into(), stub).execute()
}

#[test]
fn when_the_query_is_part_of_a_name_it_returns_matches_ignoring_case() {
    let stub = agenda_with(&["Jorge", "Georgina", "Ana"]);
    let result_query = search(&stub, "JOR");
    assert_eq!(result_query, Ok(vec![contact("Jorge")]));
}

#[test]
fn when_nothing_matches_it_returns_an_empty_list() {
    let stub = agenda_with(&["Jorge", "Ana"]);
    let result_query = search(&stub, "xyz");
    assert_eq!(result_query, Ok(vec![]));
}

#[test]
fn when_the_query_is_empty_it_returns_every_contact() {
    let stub = agenda_with(&["Jorge", "Ana"]);
    let result_query = search(&stub, "");
    assert_eq!(result_query, Ok(vec![contact("Jorge"), contact("Ana")]));
}
