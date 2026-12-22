use crate::application::use_cases::contact::remove::{RemoveContact, RemoveContactUseCase};
use crate::domain::contact::Contact;
use crate::domain::error::{AgendaError, StorageError};
use crate::unit_test::helpers::stub_storage::StubStorage;

fn jorge() -> Contact {
    Contact::new("Jorge".into(), "111".into(), "jorge@mail.com".into())
}

fn ana() -> Contact {
    Contact::new("Ana".into(), "222".into(), "ana@mail.com".into())
}

fn stub_with_jorge_and_ana() -> StubStorage {
    StubStorage {
        contacts: vec![jorge(), ana()],
        ..Default::default()
    }
}

fn remove(agenda: &mut StubStorage, name: &str) -> Result<(), AgendaError> {
    RemoveContact::new(name.into(), agenda).execute()
}

#[test]
fn when_the_contact_exists_it_is_removed_and_the_others_are_kept() {
    let mut stub = stub_with_jorge_and_ana();
    let result = remove(&mut stub, "Jorge");

    assert_eq!(result, Ok(()));
    assert_eq!(stub.contacts, [ana()]);
}

#[test]
fn when_the_name_is_blank_it_returns_an_error_and_removes_nothing() {
    for name in ["", "   "] {
        let mut stub = stub_with_jorge_and_ana();
        let result = remove(&mut stub, name);

        assert_eq!(result, Err(AgendaError::NameIsEmpty));
        assert_eq!(stub.contacts.len(), 2);
    }
}

#[test]
fn when_the_contact_does_not_exist_it_returns_not_found_and_saves_nothing() {
    let mut stub = stub_with_jorge_and_ana();

    let result = remove(&mut stub, "Luis");

    assert_eq!(result, Err(AgendaError::NotFound));
    assert_eq!(stub.contacts.len(), 2);
}

#[test]
fn when_saving_fails_it_returns_the_storage_error_and_keeps_the_contact() {
    let mut stub = StubStorage {
        write_error: Some(StorageError::Io("disk full".into())),
        ..stub_with_jorge_and_ana()
    };

    let result = remove(&mut stub, "Jorge");

    assert_eq!(
        result,
        Err(AgendaError::Storage(StorageError::Io("disk full".into())))
    );
    assert_eq!(stub.contacts.len(), 2);
}
