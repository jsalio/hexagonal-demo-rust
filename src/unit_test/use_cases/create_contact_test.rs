use crate::application::ports::contact_base::ContactRepositoryStore;
use crate::application::use_cases::contact::create::{CreateContact, CreateContactUseCase};
use crate::domain::contact::Contact;
use crate::domain::error::{AgendaError, StorageError};
use crate::unit_test::helpers::stub_storage::StubStorage;

fn jorge() -> Contact {
    Contact::new("Jorge".into(), "111".into(), "jorge@mail.com".into())
}

fn empty_store() -> StubStorage {
    StubStorage::default()
}

fn create(
    store: &mut dyn ContactRepositoryStore,
    name: &str,
    phone: &str,
    email: &str,
) -> Result<Contact, AgendaError> {
    CreateContact::new(name.into(), phone.into(), email.into(), store).execute()
}

#[test]
fn when_data_is_valid_the_contact_is_added_and_returned() {
    let mut store = empty_store();

    let result = create(&mut store, "Jorge", "111", "jorge@mail.com");

    assert_eq!(result, Ok(jorge()));
    assert_eq!(store.contacts, vec![jorge()]);
}

#[test]
fn when_a_field_is_empty_it_returns_an_error_and_adds_nothing() {
    let cases = [
        ("", "111", "jorge@mail.com", AgendaError::NameIsEmpty),
        ("Jorge", "", "jorge@mail.com", AgendaError::PhoneIsEmpty),
        ("Jorge", "111", "", AgendaError::EmailIsEmpty),
    ];
    for (name, phone, email, expected) in cases {
        let mut store = empty_store();

        let result = create(&mut store, name, phone, email);

        assert_eq!(result, Err(expected));
        assert!(store.contacts.is_empty());
    }
}

#[test]
fn when_a_field_is_only_whitespace_it_is_treated_as_empty() {
    let mut store = empty_store();

    let result = create(&mut store, "   ", "111", "jorge@mail.com");

    assert_eq!(result, Err(AgendaError::NameIsEmpty));
    assert!(store.contacts.is_empty());
}

#[test]
fn when_the_contact_already_exists_it_returns_an_error_and_does_not_add_it() {
    let mut store = StubStorage {
        contacts: vec![jorge()],
        ..Default::default()
    };

    let result = create(&mut store, "Jorge", "999", "other@mail.com");

    assert_eq!(result, Err(AgendaError::AlreadyExists));
    assert_eq!(store.contacts, vec![jorge()]);
}

#[test]
fn when_saving_fails_it_returns_the_storage_error_and_adds_nothing() {
    let mut store = StubStorage {
        write_error: Some(StorageError::Io("disk full".into())),
        ..Default::default()
    };

    let result = create(&mut store, "Jorge", "111", "jorge@mail.com");

    assert_eq!(
        result,
        Err(AgendaError::Storage(StorageError::Io("disk full".into())))
    );
    assert!(store.contacts.is_empty());
}
