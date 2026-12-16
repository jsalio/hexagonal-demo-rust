use crate::application::use_cases::contact::list::{ListContacts, ListContactsUseCase};
use crate::domain::contact::Contact;
use crate::infrastructure::repository::agenda::Agenda;
use crate::unit_test::helpers::stub_storage::StubStorage;

fn contact(name: &str) -> Contact {
    Contact::new(name.into(), "111".into(), format!("{name}@mail.com"))
}

#[test]
fn when_the_agenda_is_empty_it_returns_an_empty_list() {
    let agenda = Agenda::new(Box::new(StubStorage::default())).unwrap();

    assert!(ListContacts::new(&agenda).execute().is_empty());
}

#[test]
fn when_the_agenda_has_contacts_it_returns_them_in_order() {
    let stub = StubStorage {
        initial: vec![contact("Zoe"), contact("Ana")],
        ..Default::default()
    };
    let agenda = Agenda::new(Box::new(stub)).unwrap();

    let use_case = ListContacts::new(&agenda);

    assert_eq!(use_case.execute(), [contact("Zoe"), contact("Ana")]);
}
