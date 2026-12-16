use std::{fs, path::PathBuf};

use crate::{
    domain::contact::Contact, domain::error::StorageError,
    infrastructure::storage::sqlite_storage::SqliteStorage,
};

use crate::application::ports::storage::IStorage;

struct TempDb(PathBuf);

impl TempDb {
    fn new(test_name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("test_{}_{}.sqlite", std::process::id(), test_name));
        let _ = fs::remove_file(&path);
        Self(path)
    }

    fn path_str(&self) -> String {
        self.0.to_string_lossy().into_owned()
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn contact(name: &str) -> Contact {
    Contact::new(
        name.to_string(),
        "123456789".to_string(),
        format!("{name}@mail.com"),
    )
}

#[test]
fn when_data_base_is_new_load_return_empty() {
    let db = TempDb::new("empty");
    let storage = SqliteStorage::new(&db.path_str()).unwrap();

    assert_eq!(storage.load(), Ok(Vec::<Contact>::new()));
}

#[test]
fn when_save_and_load_it_returns_same_contacts_in_order() {
    let db = TempDb::new("roundtrip");
    let storage = SqliteStorage::new(&db.path_str()).unwrap();
    let contacts = vec![contact("Zoe"), contact("Ana")];
    assert_eq!(storage.save(&contacts), Ok(()));
    assert_eq!(storage.load(), Ok(contacts));
}

#[test]
fn when_save_twice_it_replaces_previous_data() {
    let db = TempDb::new("replace");
    let storage = SqliteStorage::new(&db.path_str()).unwrap();
    storage.save(&[contact("Ana"), contact("Luis")]).unwrap();
    storage.save(&[contact("Marta")]).unwrap();
    assert_eq!(storage.load(), Ok(vec![contact("Marta")]));
}

#[test]
fn when_reopened_the_data_persists() {
    let db = TempDb::new("reopen");
    SqliteStorage::new(&db.path_str())
        .unwrap()
        .save(&[contact("Ana")])
        .unwrap();
    let reopened = SqliteStorage::new(&db.path_str()).unwrap();
    assert_eq!(reopened.load(), Ok(vec![contact("Ana")]));
}

#[test]
fn when_path_is_invalid_new_returns_io_error() {
    let result = SqliteStorage::new("/no/such/dir/agenda.db");
    assert!(matches!(result, Err(StorageError::Io(_))));
}

#[test]
fn when_save_fails_midway_the_previous_data_is_kept() {
    let db = TempDb::new("rollback");
    // Pre-create the table with a UNIQUE name so the 2nd insert below fails.
    {
        let conn = rusqlite::Connection::open(&db.0).unwrap();
        conn.execute(
            "CREATE TABLE contacts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                phone_number TEXT NOT NULL,
                email TEXT NOT NULL
            )",
            [],
        )
        .unwrap();
    }
    let storage = SqliteStorage::new(&db.path_str()).unwrap();
    storage.save(&[contact("Ana")]).unwrap();

    let result = storage.save(&[contact("Luis"), contact("Luis")]);

    assert!(matches!(result, Err(StorageError::Io(_))));
    assert_eq!(storage.load(), Ok(vec![contact("Ana")]));
}
