use crate::application::ports::agenda_repository::AgendaRespository;
use crate::application::use_cases::contact::create::{CreateContact, CreateContactUseCase};
use crate::domain::contact::Contact;
use crate::domain::error::{AgendaError, StorageError};
use crate::infrastructure::repository::agenda::Agenda;
use crate::unit_test::helpers::stub_storage::StubStorage;

fn jorge() -> Contact {
    Contact::new("Jorge".into(), "111".into(), "jorge@mail.com".into())
}

fn empty_agenda() -> Agenda {
    Agenda::new(Box::new(StubStorage::default())).unwrap()
}

fn create(
    agenda: &mut Agenda,
    name: &str,
    phone: &str,
    email: &str,
) -> Result<Contact, AgendaError> {
    CreateContact::new(name.into(), phone.into(), email.into(), agenda).execute()
}

#[test]
fn when_data_is_valid_the_contact_is_added_and_returned() {
    let mut agenda = empty_agenda();

    let result = create(&mut agenda, "Jorge", "111", "jorge@mail.com");

    assert_eq!(result, Ok(jorge()));
    assert_eq!(agenda.count(), 1);
}

#[test]
fn when_a_field_is_empty_it_returns_an_error_and_adds_nothing() {
    let cases = [
        ("", "111", "jorge@mail.com", AgendaError::NameIsEmpty),
        ("Jorge", "", "jorge@mail.com", AgendaError::PhoneIsEmpty),
        ("Jorge", "111", "", AgendaError::EmailIsEmpty),
    ];
    for (name, phone, email, expected) in cases {
        let mut agenda = empty_agenda();

        let result = create(&mut agenda, name, phone, email);

        assert_eq!(result, Err(expected));
        assert_eq!(agenda.count(), 0);
    }
}

#[test]
fn when_a_field_is_only_whitespace_it_is_treated_as_empty() {
    let mut agenda = empty_agenda();

    let result = create(&mut agenda, "   ", "111", "jorge@mail.com");

    assert_eq!(result, Err(AgendaError::NameIsEmpty));
    assert_eq!(agenda.count(), 0);
}

#[test]
fn when_the_contact_already_exists_it_returns_an_error_and_does_not_add_it() {
    let stub = StubStorage {
        initial: vec![jorge()],
        ..Default::default()
    };
    let saved = stub.saved.clone();
    let mut agenda = Agenda::new(Box::new(stub)).unwrap();

    let result = create(&mut agenda, "Jorge", "999", "other@mail.com");

    assert_eq!(result, Err(AgendaError::AlreadyExists));
    assert_eq!(agenda.count(), 1);
    assert!(saved.lock().unwrap().is_empty());
}

#[test]
fn when_saving_fails_it_returns_the_storage_error_and_adds_nothing() {
    let stub = StubStorage {
        save_error: Some(StorageError::Io("disk full".into())),
        ..Default::default()
    };
    let mut agenda = Agenda::new(Box::new(stub)).unwrap();

    let result = create(&mut agenda, "Jorge", "111", "jorge@mail.com");

    assert_eq!(
        result,
        Err(AgendaError::Storage(StorageError::Io("disk full".into())))
    );
    assert_eq!(agenda.count(), 0);
}
