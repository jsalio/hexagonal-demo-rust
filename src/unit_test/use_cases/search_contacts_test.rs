use crate::application::use_cases::contact::search::{SearchContacts, SearchContactsUseCase};
use crate::domain::contact::Contact;
use crate::infrastructure::repository::agenda::Agenda;
use crate::unit_test::helpers::stub_storage::StubStorage;

fn contact(name: &str) -> Contact {
    Contact::new(name.into(), "111".into(), format!("{name}@mail.com"))
}

fn agenda_with(names: &[&str]) -> Agenda {
    let stub = StubStorage {
        initial: names.iter().map(|name| contact(name)).collect(),
        ..Default::default()
    };
    Agenda::new(Box::new(stub)).unwrap()
}

fn search(agenda: &Agenda, query: &str) -> Vec<Contact> {
    SearchContacts::new(query.into(), agenda).execute()
}

#[test]
fn when_the_query_is_part_of_a_name_it_returns_matches_ignoring_case() {
    let agenda = agenda_with(&["Jorge", "Georgina", "Ana"]);

    assert_eq!(search(&agenda, "JOR"), vec![contact("Jorge")]);
}

#[test]
fn when_nothing_matches_it_returns_an_empty_list() {
    let agenda = agenda_with(&["Jorge", "Ana"]);

    assert!(search(&agenda, "xyz").is_empty());
}

#[test]
fn when_the_query_is_empty_it_returns_every_contact() {
    let agenda = agenda_with(&["Jorge", "Ana"]);

    assert_eq!(search(&agenda, ""), vec![contact("Jorge"), contact("Ana")]);
}
