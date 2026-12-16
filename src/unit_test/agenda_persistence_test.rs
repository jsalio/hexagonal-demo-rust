use std::rc::Rc;

use crate::contact::Contact;
use crate::contract::contact_repository::AgendaRespository;
use crate::enums::agenda_errors::{AgendaError, StorageError};
use crate::storage::agenda::Agenda;
use crate::unit_test::stub_storage::StubStorage;

fn jorge() -> Contact {
    Contact::new("Jorge".into(), "111".into(), "jorge@mail.com".into())
}

fn disk_full() -> StorageError {
    StorageError::Io("disk full".into())
}

// ---------- Agenda::new ----------

#[test]
fn when_storage_has_contacts_agenda_loads_them() {
    let stub = StubStorage {
        initial: vec![jorge()],
        ..Default::default()
    };

    let agenda = Agenda::new(Box::new(stub)).unwrap();

    assert_eq!(agenda.count(), 1);
}

#[test]
fn when_storage_reports_not_found_agenda_starts_empty() {
    let stub = StubStorage {
        load_error: Some(StorageError::NotFound),
        ..Default::default()
    };

    let agenda = Agenda::new(Box::new(stub)).unwrap();

    assert_eq!(agenda.count(), 0);
}

#[test]
fn when_storage_data_is_corrupt_agenda_creation_fails() {
    let error = StorageError::FormatError("bad json".into());
    let stub = StubStorage {
        load_error: Some(error.clone()),
        ..Default::default()
    };

    assert_eq!(Agenda::new(Box::new(stub)).err(), Some(error));
}

#[test]
fn when_storage_io_fails_agenda_creation_fails() {
    let stub = StubStorage {
        load_error: Some(disk_full()),
        ..Default::default()
    };

    assert_eq!(Agenda::new(Box::new(stub)).err(), Some(disk_full()));
}

// ---------- automatic persistence ----------

#[test]
fn when_add_contact_succeeds_it_saves_the_updated_list() {
    let stub = StubStorage::default();
    let saved = Rc::clone(&stub.saved);
    let mut agenda = Agenda::new(Box::new(stub)).unwrap();

    assert_eq!(agenda.add_contact(jorge()), Ok(()));

    assert_eq!(saved.borrow().len(), 1);
    assert_eq!(saved.borrow()[0], vec![jorge()]);
}

#[test]
fn when_add_duplicate_it_does_not_save() {
    let stub = StubStorage {
        initial: vec![jorge()],
        ..Default::default()
    };
    let saved = Rc::clone(&stub.saved);
    let mut agenda = Agenda::new(Box::new(stub)).unwrap();

    assert_eq!(agenda.add_contact(jorge()), Err(AgendaError::AlreadyExists));

    assert!(saved.borrow().is_empty());
}

#[test]
fn when_remove_contact_succeeds_it_saves_the_updated_list() {
    let stub = StubStorage {
        initial: vec![jorge()],
        ..Default::default()
    };
    let saved = Rc::clone(&stub.saved);
    let mut agenda = Agenda::new(Box::new(stub)).unwrap();

    assert_eq!(agenda.remove_contact("Jorge"), Ok(()));

    assert_eq!(saved.borrow().len(), 1);
    assert!(saved.borrow()[0].is_empty());
}

#[test]
fn when_edit_contact_succeeds_it_saves_the_updated_list() {
    let stub = StubStorage {
        initial: vec![jorge()],
        ..Default::default()
    };
    let saved = Rc::clone(&stub.saved);
    let mut agenda = Agenda::new(Box::new(stub)).unwrap();
    let edited = Contact::new("Jorge".into(), "999".into(), "new@mail.com".into());

    assert_eq!(agenda.edit("Jorge", edited.clone()), Ok(()));

    assert_eq!(saved.borrow().len(), 1);
    assert_eq!(saved.borrow()[0], vec![edited]);
}

// ---------- failed save keeps memory unchanged ----------

#[test]
fn when_save_fails_on_add_it_returns_error_and_agenda_is_unchanged() {
    let stub = StubStorage {
        save_error: Some(disk_full()),
        ..Default::default()
    };
    let mut agenda = Agenda::new(Box::new(stub)).unwrap();

    assert_eq!(
        agenda.add_contact(jorge()),
        Err(AgendaError::Storage(disk_full()))
    );

    assert_eq!(agenda.count(), 0);
}

#[test]
fn when_save_fails_on_edit_it_returns_error_and_contact_is_unchanged() {
    let stub = StubStorage {
        initial: vec![jorge()],
        save_error: Some(disk_full()),
        ..Default::default()
    };
    let mut agenda = Agenda::new(Box::new(stub)).unwrap();
    let edited = Contact::new("Jorge".into(), "999".into(), "new@mail.com".into());

    assert_eq!(
        agenda.edit("Jorge", edited),
        Err(AgendaError::Storage(disk_full()))
    );

    assert_eq!(agenda.get_contact("Jorge"), Some(&jorge()));
}

#[test]
fn when_save_fails_on_remove_it_returns_error_and_contact_is_kept() {
    let stub = StubStorage {
        initial: vec![jorge()],
        save_error: Some(disk_full()),
        ..Default::default()
    };
    let mut agenda = Agenda::new(Box::new(stub)).unwrap();

    assert_eq!(
        agenda.remove_contact("Jorge"),
        Err(AgendaError::Storage(disk_full()))
    );

    assert_eq!(agenda.count(), 1);
}
