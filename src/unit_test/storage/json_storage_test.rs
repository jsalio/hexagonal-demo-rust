use std::fs;
use std::path::PathBuf;

use crate::application::ports::storage::IStorage;
use crate::domain::contact::Contact;
use crate::domain::error::StorageError;
use crate::infrastructure::storage::json_storage::JsonStorage;
use crate::infrastructure::storage::memory_storage::MemoryStorage;
struct TempFile(PathBuf);

impl TempFile {
    fn new(test_name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "mini_agend_{}_{}.json",
            std::process::id(),
            test_name
        ));
        let _ = fs::remove_file(&path);
        Self(path)
    }

    fn path_str(&self) -> String {
        self.0.to_string_lossy().into_owned()
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn sample_contacts() -> Vec<Contact> {
    vec![
        Contact::new(
            String::from("Jorge"),
            String::from("123456789"),
            String::from("jorge@mail.com"),
        ),
        Contact::new(
            String::from("Ana"),
            String::from("987654321"),
            String::from("ana@mail.com"),
        ),
    ]
}

fn assert_contacts_eq(actual: &[Contact], expected: &[Contact]) {
    assert_eq!(actual.len(), expected.len());
    for (a, e) in actual.iter().zip(expected.iter()) {
        assert_eq!(a.name, e.name);
        assert_eq!(a.phone_number, e.phone_number);
        assert_eq!(a.email, e.email);
    }
}

#[test]
fn when_save_and_load_contacts_it_returns_same_contacts() {
    let temp = TempFile::new("round_trip");
    let storage = JsonStorage::new(temp.path_str());
    let expected = sample_contacts();

    assert_eq!(storage.save(&expected), Ok(()));

    let loaded = storage.load().expect("Should load saved contacts");
    assert_contacts_eq(&loaded, &expected);
}

#[test]
fn when_save_empty_list_and_load_it_returns_empty_vec() {
    let temp = TempFile::new("empty_list");
    let storage = JsonStorage::new(temp.path_str());
    let empty: Vec<Contact> = Vec::new();

    assert_eq!(storage.save(&empty), Ok(()));

    let loaded = storage.load().expect("Should load empty contact list");
    assert!(loaded.is_empty());
}

#[test]
fn when_save_twice_to_same_file_it_overwrites_previous_data() {
    let temp = TempFile::new("overwrite");
    let storage = JsonStorage::new(temp.path_str());

    assert_eq!(storage.save(&sample_contacts()), Ok(()));

    let updated = vec![Contact::new(
        String::from("Carlos"),
        String::from("555555555"),
        String::from("carlos@mail.com"),
    )];
    assert_eq!(storage.save(&updated), Ok(()));

    let loaded = storage.load().expect("Should load overwritten contacts");
    assert_contacts_eq(&loaded, &updated);
}

#[test]
fn when_load_non_existent_file_it_returns_error() {
    let temp = TempFile::new("non_existent");
    let storage = JsonStorage::new(temp.path_str());

    assert_eq!(storage.load(), Err(StorageError::NotFound));
}

#[test]
fn when_load_invalid_json_it_returns_format_error() {
    let temp = TempFile::new("invalid_json");
    fs::write(&temp.0, "{not valid json").expect("Failed to write fixture");
    let storage = JsonStorage::new(temp.path_str());

    assert!(matches!(storage.load(), Err(StorageError::FormatError(_))));
}

#[test]
fn when_load_json_with_wrong_schema_it_returns_format_error() {
    let temp = TempFile::new("wrong_schema");
    fs::write(&temp.0, r#"{"unexpected": 123}"#).expect("Failed to write fixture");
    let storage = JsonStorage::new(temp.path_str());

    assert!(matches!(storage.load(), Err(StorageError::FormatError(_))));
}

#[test]
fn when_save_to_invalid_path_it_returns_error() {
    let invalid_path = std::env::temp_dir()
        .join("mini_agend_non_existent_dir_12345")
        .join("contacts.json")
        .to_string_lossy()
        .into_owned();
    let storage = JsonStorage::new(invalid_path);

    assert!(storage.save(&sample_contacts()).is_err());
}

#[test]
fn when_save_and_load_it_returns_some_contacts() {
    let storage = MemoryStorage::default();
    let contacts = vec![Contact::new(
        "Ana".into(),
        "123".into(),
        "a@mail.com".into(),
    )];

    assert_eq!(storage.save(&contacts), Ok(()));
    let loaded = storage.load().unwrap();

    assert_eq!(loaded, contacts);
}

#[test]
fn when_save_succeeds_no_temporary_file_is_left() {
    let temp = TempFile::new("no_tmp_left");
    let storage = JsonStorage::new(temp.path_str());

    assert_eq!(storage.save(&sample_contacts()), Ok(()));

    assert!(!PathBuf::from(format!("{}.tmp", temp.path_str())).exists());
}

#[test]
fn when_temporary_file_cannot_be_written_the_original_is_kept() {
    let temp = TempFile::new("keep_original");
    let storage = JsonStorage::new(temp.path_str());
    assert_eq!(storage.save(&sample_contacts()), Ok(()));
    let original = fs::read_to_string(&temp.0).unwrap();

    // A directory squatting on the temp path makes File::create fail.
    let tmp_path = format!("{}.tmp", temp.path_str());
    fs::create_dir(&tmp_path).unwrap();
    let result = storage.save(&[]);
    fs::remove_dir(&tmp_path).unwrap();

    assert!(matches!(result, Err(StorageError::Io(_))));
    assert_eq!(fs::read_to_string(&temp.0).unwrap(), original);
}
