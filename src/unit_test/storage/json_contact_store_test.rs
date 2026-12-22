use crate::application::ports::contact_base::ContactRepositoryStore;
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
fn delete_removes_the_contact_with_that_name() {
    let file = TempFile::new("json_delete_removes_the_contact_with_that_name", "json");
    store_contract::delete_removes_the_contact_with_that_name(&|| open(&file.path_str()));
}

#[test]
fn clear_removes_everything() {
    let file = TempFile::new("json_clear_removes_everything", "json");
    store_contract::clear_removes_everything(&|| open(&file.path_str()));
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
