use crate::application::ports::contact_base::ContactRepositoryStore;
use crate::domain::error::StorageError;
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
fn delete_removes_the_contact_with_that_name() {
    let file = TempFile::new("sqlite_delete_removes_the_contact_with_that_name", "sqlite");
    store_contract::delete_removes_the_contact_with_that_name(&|| open(&file.path_str()));
}

#[test]
fn clear_removes_everything() {
    let file = TempFile::new("sqlite_clear_removes_everything", "sqlite");
    store_contract::clear_removes_everything(&|| open(&file.path_str()));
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
