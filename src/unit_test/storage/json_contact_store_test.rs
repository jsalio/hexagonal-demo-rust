use std::fs;

use crate::application::ports::contact_base::ContactRepositoryStore;
use crate::domain::contact::Contact;
use crate::domain::error::{AgendaError, StorageError};
use crate::infrastructure::storage::json_contact_store::JsonContactStore;
use crate::unit_test::helpers::{store_contract, temp_file::TempFile};

fn open(path: &str) -> Box<dyn ContactRepositoryStore + Send> {
    Box::new(JsonContactStore::new(path.to_string()))
}

#[test]
fn a_new_store_is_empty() {
    let file = TempFile::new("json_a_new_store_is_empty", "json");
    store_contract::a_new_store_is_empty(&|| open(&file.path_str()));
}

#[test]
fn saving_a_name_that_exists_returns_already_exists_and_keeps_the_first() {
    let file = TempFile::new(
        "json_saving_a_name_that_exists_returns_already_exists_and_keeps_the_first",
        "json",
    );
    store_contract::saving_a_name_that_exists_returns_already_exists_and_keeps_the_first(&|| {
        open(&file.path_str())
    });
}

#[test]
fn saved_contacts_come_back_in_insertion_order() {
    let file = TempFile::new("json_saved_contacts_come_back_in_insertion_order", "json");
    store_contract::saved_contacts_come_back_in_insertion_order(&|| open(&file.path_str()));
}

#[test]
fn update_replaces_the_phone_and_email_of_the_named_contact() {
    let file = TempFile::new(
        "json_update_replaces_the_phone_and_email_of_the_named_contact",
        "json",
    );
    store_contract::update_replaces_the_phone_and_email_of_the_named_contact(&|| {
        open(&file.path_str())
    });
}

#[test]
fn update_of_an_unknown_name_is_not_found_and_changes_nothing() {
    let file = TempFile::new(
        "json_update_of_an_unknown_name_is_not_found_and_changes_nothing",
        "json",
    );
    store_contract::update_of_an_unknown_name_is_not_found_and_changes_nothing(&|| {
        open(&file.path_str())
    });
}

#[test]
fn delete_one_removes_only_the_matching_contact() {
    let file = TempFile::new("json_delete_one_removes_only_the_matching_contact", "json");
    store_contract::delete_one_removes_only_the_matching_contact(&|| open(&file.path_str()));
}

#[test]
fn delete_one_without_a_match_is_not_found() {
    let file = TempFile::new("json_delete_one_without_a_match_is_not_found", "json");
    store_contract::delete_one_without_a_match_is_not_found(&|| open(&file.path_str()));
}

#[test]
fn delete_one_twice_removes_it_once_and_then_reports_not_found() {
    let file = TempFile::new(
        "json_delete_one_twice_removes_it_once_and_then_reports_not_found",
        "json",
    );
    store_contract::delete_one_twice_removes_it_once_and_then_reports_not_found(&|| {
        open(&file.path_str())
    });
}

#[test]
fn predicates_filter_find_count_and_check_existence() {
    let file = TempFile::new(
        "json_predicates_filter_find_count_and_check_existence",
        "json",
    );
    store_contract::predicates_filter_find_count_and_check_existence(&|| open(&file.path_str()));
}

#[test]
fn data_is_still_there_after_reopening() {
    let file = TempFile::new("json_data_is_still_there_after_reopening", "json");
    store_contract::data_is_still_there_after_reopening(&|| open(&file.path_str()));
}

#[test]
fn changes_made_through_one_instance_are_seen_by_another() {
    let file = TempFile::new(
        "json_changes_made_through_one_instance_are_seen_by_another",
        "json",
    );
    store_contract::changes_made_through_one_instance_are_seen_by_another(&|| {
        open(&file.path_str())
    });
}

// ---------- what is specific to the JSON file ----------

fn jorge() -> Contact {
    Contact::new("Jorge".into(), "111".into(), "jorge@mail.com".into())
}

#[test]
fn when_the_file_is_not_valid_json_reading_returns_a_format_error() {
    let file = TempFile::new("json_invalid", "json");
    fs::write(file.path(), "{not valid json").unwrap();

    let result = open(&file.path_str()).all();

    assert!(matches!(
        result,
        Err(AgendaError::Storage(StorageError::FormatError(_)))
    ));
}

#[test]
fn when_the_file_has_the_wrong_shape_reading_returns_a_format_error() {
    let file = TempFile::new("json_wrong_shape", "json");
    fs::write(file.path(), r#"{"unexpected": 123}"#).unwrap();

    let result = open(&file.path_str()).all();

    assert!(matches!(
        result,
        Err(AgendaError::Storage(StorageError::FormatError(_)))
    ));
}

#[test]
fn when_the_directory_does_not_exist_saving_returns_an_io_error() {
    let path = std::env::temp_dir()
        .join("mini_agend_no_such_dir_12345")
        .join("contacts.json")
        .to_string_lossy()
        .into_owned();

    let result = open(&path).save(&jorge());

    assert!(matches!(
        result,
        Err(AgendaError::Storage(StorageError::Io(_)))
    ));
}

#[test]
fn when_saving_succeeds_no_temporary_file_is_left() {
    let file = TempFile::new("json_no_tmp", "json");

    open(&file.path_str()).save(&jorge()).unwrap();

    assert!(!std::path::Path::new(&format!("{}.tmp", file.path_str())).exists());
}

#[test]
fn when_the_temporary_file_cannot_be_written_the_original_is_kept() {
    let file = TempFile::new("json_keep_original", "json");
    let mut store = open(&file.path_str());
    store.save(&jorge()).unwrap();
    let original = fs::read_to_string(file.path()).unwrap();

    // A directory squatting on the temporary path makes File::create fail.
    let tmp_path = format!("{}.tmp", file.path_str());
    fs::create_dir(&tmp_path).unwrap();
    let result = store.delete_one(&|_| true);
    fs::remove_dir(&tmp_path).unwrap();

    assert!(matches!(
        result,
        Err(AgendaError::Storage(StorageError::Io(_)))
    ));
    assert_eq!(fs::read_to_string(file.path()).unwrap(), original);
}
