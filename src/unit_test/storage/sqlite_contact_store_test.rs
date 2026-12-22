use std::sync::{Arc, Barrier};
use std::thread;
use std::time::{Duration, Instant};

use crate::application::ports::contact_base::ContactRepositoryStore;
use crate::application::ports::repository_base::{ReadOperations, WriteOperations};
use crate::domain::contact::Contact;
use crate::domain::error::{AgendaError, StorageError};
use crate::infrastructure::storage::db::contact_store::SqliteContactStore;
use crate::unit_test::helpers::{store_contract, temp_file::TempFile};

fn open(path: &str) -> Box<dyn ContactRepositoryStore + Send> {
    Box::new(SqliteContactStore::new(path).unwrap())
}

#[test]
fn a_new_store_is_empty() {
    let file = TempFile::new("sqlite_a_new_store_is_empty", "sqlite");
    store_contract::a_new_store_is_empty(&|| open(&file.path_str()));
}

#[test]
fn saved_contacts_come_back_in_insertion_order() {
    let file = TempFile::new(
        "sqlite_saved_contacts_come_back_in_insertion_order",
        "sqlite",
    );
    store_contract::saved_contacts_come_back_in_insertion_order(&|| open(&file.path_str()));
}

#[test]
fn update_replaces_the_phone_and_email_of_the_named_contact() {
    let file = TempFile::new(
        "sqlite_update_replaces_the_phone_and_email_of_the_named_contact",
        "sqlite",
    );
    store_contract::update_replaces_the_phone_and_email_of_the_named_contact(&|| {
        open(&file.path_str())
    });
}

#[test]
fn update_of_an_unknown_name_is_not_found_and_changes_nothing() {
    let file = TempFile::new(
        "sqlite_update_of_an_unknown_name_is_not_found_and_changes_nothing",
        "sqlite",
    );
    store_contract::update_of_an_unknown_name_is_not_found_and_changes_nothing(&|| {
        open(&file.path_str())
    });
}

#[test]
fn delete_one_removes_only_the_matching_contact() {
    let file = TempFile::new(
        "sqlite_delete_one_removes_only_the_matching_contact",
        "sqlite",
    );
    store_contract::delete_one_removes_only_the_matching_contact(&|| open(&file.path_str()));
}

#[test]
fn delete_one_without_a_match_is_not_found() {
    let file = TempFile::new("sqlite_delete_one_without_a_match_is_not_found", "sqlite");
    store_contract::delete_one_without_a_match_is_not_found(&|| open(&file.path_str()));
}

#[test]
fn delete_one_twice_removes_it_once_and_then_reports_not_found() {
    let file = TempFile::new(
        "sqlite_delete_one_twice_removes_it_once_and_then_reports_not_found",
        "sqlite",
    );
    store_contract::delete_one_twice_removes_it_once_and_then_reports_not_found(&|| {
        open(&file.path_str())
    });
}

#[test]
fn predicates_filter_find_count_and_check_existence() {
    let file = TempFile::new(
        "sqlite_predicates_filter_find_count_and_check_existence",
        "sqlite",
    );
    store_contract::predicates_filter_find_count_and_check_existence(&|| open(&file.path_str()));
}

#[test]
fn data_is_still_there_after_reopening() {
    let file = TempFile::new("sqlite_data_is_still_there_after_reopening", "sqlite");
    store_contract::data_is_still_there_after_reopening(&|| open(&file.path_str()));
}

#[test]
fn changes_made_through_one_instance_are_seen_by_another() {
    let file = TempFile::new(
        "sqlite_changes_made_through_one_instance_are_seen_by_another",
        "sqlite",
    );
    store_contract::changes_made_through_one_instance_are_seen_by_another(&|| {
        open(&file.path_str())
    });
}

#[test]
fn when_the_path_is_invalid_opening_the_store_returns_an_io_error() {
    let result = SqliteContactStore::new("/no/such/dir/agenda.db");

    assert!(matches!(result, Err(StorageError::Io(_))));
}

// ---------- what is specific to SQLite: uniqueness, WAL and waiting for locks ----------

fn ana(phone: &str) -> Contact {
    Contact::new("Ana".into(), phone.into(), "ana@mail.com".into())
}

fn raw(file: &TempFile) -> rusqlite::Connection {
    rusqlite::Connection::open(file.path()).unwrap()
}

#[test]
fn saving_a_name_that_exists_returns_already_exists_and_keeps_the_first() {
    let file = TempFile::new("sqlite_duplicate", "sqlite");
    let mut store = SqliteContactStore::new(&file.path_str()).unwrap();
    store.save(&ana("111")).unwrap();

    assert_eq!(store.save(&ana("999")), Err(AgendaError::AlreadyExists));

    assert_eq!(store.all(), Ok(vec![ana("111")]));
}

#[test]
fn when_many_connections_create_the_same_name_at_once_exactly_one_wins() {
    let file = TempFile::new("sqlite_race", "sqlite");
    let path = file.path_str();
    SqliteContactStore::new(&path).unwrap(); // create the schema before the race
    let threads = 8;
    let barrier = Arc::new(Barrier::new(threads));

    let handles: Vec<_> = (0..threads)
        .map(|i| {
            let (path, barrier) = (path.clone(), barrier.clone());
            thread::spawn(move || {
                let mut store = SqliteContactStore::new(&path).unwrap();
                barrier.wait();
                store.save(&ana(&i.to_string()))
            })
        })
        .collect();
    let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();

    assert_eq!(
        results.iter().filter(|r| r.is_ok()).count(),
        1,
        "{results:?}"
    );
    assert!(
        results
            .iter()
            .filter(|r| r.is_err())
            .all(|r| *r == Err(AgendaError::AlreadyExists)),
        "{results:?}"
    );
    assert_eq!(open(&path).all().unwrap().len(), 1);
}

#[test]
fn the_database_is_switched_to_wal_mode() {
    let file = TempFile::new("sqlite_wal", "sqlite");
    let _store = SqliteContactStore::new(&file.path_str()).unwrap();

    let mode: String = raw(&file)
        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
        .unwrap();

    assert_eq!(mode, "wal");
}

#[test]
fn a_database_created_before_the_unique_index_gets_it_and_keeps_its_data() {
    let file = TempFile::new("sqlite_old_schema", "sqlite");
    raw(&file)
        .execute_batch(
            "CREATE TABLE contacts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                phone_number TEXT NOT NULL,
                email TEXT NOT NULL
            );
            INSERT INTO contacts (name, phone_number, email) VALUES ('Ana', '111', 'ana@mail.com');",
        )
        .unwrap();

    let mut store = SqliteContactStore::new(&file.path_str()).unwrap();

    assert_eq!(store.all(), Ok(vec![ana("111")]));
    assert_eq!(store.save(&ana("999")), Err(AgendaError::AlreadyExists));
}

#[test]
fn a_database_that_already_has_repeated_names_is_reported_and_left_untouched() {
    let file = TempFile::new("sqlite_existing_duplicates", "sqlite");
    raw(&file)
        .execute_batch(
            "CREATE TABLE contacts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                phone_number TEXT NOT NULL,
                email TEXT NOT NULL
            );
            INSERT INTO contacts (name, phone_number, email) VALUES ('Ana', '111', 'a@mail.com');
            INSERT INTO contacts (name, phone_number, email) VALUES ('Ana', '222', 'b@mail.com');",
        )
        .unwrap();

    let result = SqliteContactStore::new(&file.path_str());

    match result {
        Err(StorageError::Io(message)) => assert!(message.contains("repeated names"), "{message}"),
        Err(other) => panic!("unexpected error: {other:?}"),
        Ok(_) => panic!("opening must fail when the names cannot be made unique"),
    }
    let rows: i64 = raw(&file)
        .query_row("SELECT COUNT(*) FROM contacts", [], |row| row.get(0))
        .unwrap();
    assert_eq!(rows, 2);
}

#[test]
fn every_connection_waits_ten_seconds_for_locks() {
    let file = TempFile::new("sqlite_busy_timeout", "sqlite");
    let store = SqliteContactStore::new(&file.path_str()).unwrap();

    let milliseconds = store.busy_timeout_milliseconds();

    assert_eq!(milliseconds, 10_000);
}

#[test]
fn a_write_waits_for_another_connection_to_release_its_lock() {
    let file = TempFile::new("sqlite_busy", "sqlite");
    let path = file.path_str();
    let mut store = SqliteContactStore::new(&path).unwrap();

    let locker = raw(&file);
    locker.execute_batch("BEGIN IMMEDIATE").unwrap();
    let release = thread::spawn(move || {
        thread::sleep(Duration::from_millis(400));
        locker.execute_batch("COMMIT").unwrap();
    });

    let started = Instant::now();
    let result = store.save(&ana("111"));
    release.join().unwrap();

    assert_eq!(result, Ok(()));
    assert!(started.elapsed() >= Duration::from_millis(300));
    assert_eq!(store.all(), Ok(vec![ana("111")]));
}
