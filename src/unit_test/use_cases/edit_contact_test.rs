use crate::application::ports::agenda_repository::AgendaRespository;
use crate::application::use_cases::contact::edit::{EditContact, EditContactUseCase};
use crate::domain::contact::Contact;
use crate::domain::error::{AgendaError, StorageError};
use crate::infrastructure::repository::agenda::Agenda;
use crate::unit_test::helpers::stub_storage::StubStorage;

fn jorge() -> Contact {
    Contact::new("Jorge".into(), "111".into(), "jorge@mail.com".into())
}

fn stub_with_jorge() -> StubStorage {
    StubStorage {
        initial: vec![jorge()],
        ..Default::default()
    }
}

fn edit(agenda: &mut Agenda, name: &str, phone: &str, email: &str) -> Result<Contact, AgendaError> {
    EditContact::new(name.into(), phone.into(), email.into(), agenda).execute()
}

#[test]
fn when_data_is_valid_the_contact_is_updated_and_returned() {
    let stub = stub_with_jorge();
    let saved = stub.saved.clone();
    let mut agenda = Agenda::new(Box::new(stub)).unwrap();
    let updated = Contact::new("Jorge".into(), "222".into(), "new@mail.com".into());

    let result = edit(&mut agenda, "Jorge", "222", "new@mail.com");

    assert_eq!(result, Ok(updated.clone()));
    assert_eq!(agenda.get_contact("Jorge"), Some(&updated));
    assert_eq!(saved.borrow().len(), 1);
}

#[test]
fn when_a_field_is_empty_it_returns_an_error_and_changes_nothing() {
    let cases = [
        ("", "222", "new@mail.com", AgendaError::NameIsEmpty),
        ("Jorge", "", "new@mail.com", AgendaError::PhoneIsEmpty),
        ("Jorge", "222", "", AgendaError::EmailIsEmpty),
    ];
    for (name, phone, email, expected) in cases {
        let mut agenda = Agenda::new(Box::new(stub_with_jorge())).unwrap();

        let result = edit(&mut agenda, name, phone, email);

        assert_eq!(result, Err(expected));
        assert_eq!(agenda.get_contact("Jorge"), Some(&jorge()));
    }
}

#[test]
fn when_a_field_is_only_whitespace_it_is_treated_as_empty() {
    let mut agenda = Agenda::new(Box::new(stub_with_jorge())).unwrap();

    let result = edit(&mut agenda, "Jorge", "   ", "new@mail.com");

    assert_eq!(result, Err(AgendaError::PhoneIsEmpty));
    assert_eq!(agenda.get_contact("Jorge"), Some(&jorge()));
}

#[test]
fn when_the_contact_does_not_exist_it_returns_not_found_and_saves_nothing() {
    let stub = stub_with_jorge();
    let saved = stub.saved.clone();
    let mut agenda = Agenda::new(Box::new(stub)).unwrap();

    let result = edit(&mut agenda, "Luis", "222", "new@mail.com");

    assert_eq!(result, Err(AgendaError::NotFound));
    assert!(saved.borrow().is_empty());
}

#[test]
fn when_saving_fails_it_returns_the_storage_error_and_keeps_the_old_data() {
    let stub = StubStorage {
        save_error: Some(StorageError::Io("disk full".into())),
        ..stub_with_jorge()
    };
    let mut agenda = Agenda::new(Box::new(stub)).unwrap();

    let result = edit(&mut agenda, "Jorge", "222", "new@mail.com");

    assert_eq!(
        result,
        Err(AgendaError::Storage(StorageError::Io("disk full".into())))
    );
    assert_eq!(agenda.get_contact("Jorge"), Some(&jorge()));
}
