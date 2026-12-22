//! What happens to the stored data when the storage works or fails, seen through the use cases.
//!
//! These tests never call the stub directly: a test that only asks the stub for the error it
//! was configured with proves nothing about the application.

use crate::application::use_cases::contact::create::{CreateContact, CreateContactUseCase};
use crate::application::use_cases::contact::edit::{EditContact, EditContactUseCase};
use crate::application::use_cases::contact::list::{ListContacts, ListContactsUseCase};
use crate::application::use_cases::contact::remove::{RemoveContact, RemoveContactUseCase};
use crate::application::use_cases::contact::search::{SearchContacts, SearchContactsUseCase};
use crate::domain::contact::Contact;
use crate::domain::error::{AgendaError, StorageError};
use crate::unit_test::helpers::stub_storage::StubStorage;

fn jorge() -> Contact {
    Contact::new("Jorge".into(), "111".into(), "jorge@mail.com".into())
}

fn jorge_edited() -> Contact {
    Contact::new("Jorge".into(), "999".into(), "new@mail.com".into())
}

fn disk_full() -> StorageError {
    StorageError::Io("disk full".into())
}

fn stub_with_jorge() -> StubStorage {
    StubStorage {
        contacts: vec![jorge()],
        ..Default::default()
    }
}

fn create_jorge(stub: &mut StubStorage) -> Result<Contact, AgendaError> {
    CreateContact::new("Jorge".into(), "111".into(), "jorge@mail.com".into(), stub).execute()
}

fn edit_jorge(stub: &mut StubStorage) -> Result<Contact, AgendaError> {
    EditContact::new("Jorge".into(), "999".into(), "new@mail.com".into(), stub).execute()
}

fn remove_jorge(stub: &mut StubStorage) -> Result<(), AgendaError> {
    RemoveContact::new("Jorge".into(), stub).execute()
}

// ---------- reading fails: the first action reports it ----------

#[test]
fn when_storage_data_is_corrupt_searching_returns_the_storage_error() {
    let error = StorageError::FormatError("bad json".into());
    let stub = StubStorage {
        read_error: Some(error.clone()),
        ..Default::default()
    };

    let result = SearchContacts::new("Jorge".into(), &stub).execute();

    assert_eq!(result, Err(AgendaError::Storage(error)));
}

#[test]
fn when_storage_io_fails_listing_returns_the_storage_error() {
    let stub = StubStorage {
        read_error: Some(disk_full()),
        ..Default::default()
    };

    let result = ListContacts::new(&stub).execute();

    assert_eq!(result, Err(AgendaError::Storage(disk_full())));
}

#[test]
fn when_storage_io_fails_creating_returns_the_storage_error_and_writes_nothing() {
    let mut stub = StubStorage {
        read_error: Some(disk_full()),
        ..Default::default()
    };

    let result = create_jorge(&mut stub);

    assert_eq!(result, Err(AgendaError::Storage(disk_full())));
    assert!(stub.contacts.is_empty());
}

#[test]
fn when_storage_io_fails_editing_returns_the_storage_error_and_the_contact_is_unchanged() {
    let mut stub = stub_with_jorge();
    stub.read_error = Some(disk_full());

    let result = edit_jorge(&mut stub);

    assert_eq!(result, Err(AgendaError::Storage(disk_full())));
    assert_eq!(stub.contacts, vec![jorge()]);
}

#[test]
fn when_storage_io_fails_removing_returns_the_storage_error_and_the_contact_is_kept() {
    let mut stub = stub_with_jorge();
    stub.read_error = Some(disk_full());

    let result = remove_jorge(&mut stub);

    assert_eq!(result, Err(AgendaError::Storage(disk_full())));
    assert_eq!(stub.contacts, vec![jorge()]);
}

// ---------- writing succeeds: the storage ends up with the change ----------

#[test]
fn when_create_succeeds_the_contact_is_stored() {
    let mut stub = StubStorage::default();

    assert_eq!(create_jorge(&mut stub), Ok(jorge()));

    assert_eq!(stub.contacts, vec![jorge()]);
}

#[test]
fn when_edit_succeeds_the_stored_contact_has_the_new_data() {
    let mut stub = stub_with_jorge();

    assert_eq!(edit_jorge(&mut stub), Ok(jorge_edited()));

    assert_eq!(stub.contacts, vec![jorge_edited()]);
}

#[test]
fn when_remove_succeeds_the_contact_is_no_longer_stored() {
    let mut stub = stub_with_jorge();

    assert_eq!(remove_jorge(&mut stub), Ok(()));

    assert!(stub.contacts.is_empty());
}

// ---------- writing fails: the stored data stays as it was ----------

#[test]
fn when_saving_fails_on_create_it_returns_the_error_and_nothing_is_stored() {
    let mut stub = StubStorage {
        write_error: Some(disk_full()),
        ..Default::default()
    };

    let result = create_jorge(&mut stub);

    assert_eq!(result, Err(AgendaError::Storage(disk_full())));
    assert!(stub.contacts.is_empty());
}

#[test]
fn when_saving_fails_on_edit_it_returns_the_error_and_the_contact_is_unchanged() {
    let mut stub = stub_with_jorge();
    stub.write_error = Some(disk_full());

    let result = edit_jorge(&mut stub);

    assert_eq!(result, Err(AgendaError::Storage(disk_full())));
    assert_eq!(stub.contacts, vec![jorge()]);
}

#[test]
fn when_saving_fails_on_remove_it_returns_the_error_and_the_contact_is_kept() {
    let mut stub = stub_with_jorge();
    stub.write_error = Some(disk_full());

    let result = remove_jorge(&mut stub);

    assert_eq!(result, Err(AgendaError::Storage(disk_full())));
    assert_eq!(stub.contacts, vec![jorge()]);
}
