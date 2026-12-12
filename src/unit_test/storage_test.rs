mod storage_test {
    use std::fs;
    use std::path::PathBuf;

    use crate::contact::Contact;
    use crate::storage::json_storage::JsonStorage;
    use crate::storage::save::IStorage;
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

        assert_eq!(storage.save(&expected), None);

        let loaded = storage.load().expect("Should load saved contacts");
        assert_contacts_eq(&loaded, &expected);
    }

    #[test]
    fn when_save_empty_list_and_load_it_returns_empty_vec() {
        let temp = TempFile::new("empty_list");
        let storage = JsonStorage::new(temp.path_str());
        let empty: Vec<Contact> = Vec::new();

        assert_eq!(storage.save(&empty), None);

        let loaded = storage.load().expect("Should load empty contact list");
        assert!(loaded.is_empty());
    }

    #[test]
    fn when_save_twice_to_same_file_it_overwrites_previous_data() {
        let temp = TempFile::new("overwrite");
        let storage = JsonStorage::new(temp.path_str());

        assert_eq!(storage.save(&sample_contacts()), None);

        let updated = vec![Contact::new(
            String::from("Carlos"),
            String::from("555555555"),
            String::from("carlos@mail.com"),
        )];
        assert_eq!(storage.save(&updated), None);

        let loaded = storage.load().expect("Should load overwritten contacts");
        assert_contacts_eq(&loaded, &updated);
    }

    #[test]
    fn when_load_non_existent_file_it_returns_error() {
        let temp = TempFile::new("non_existent");
        let storage = JsonStorage::new(temp.path_str());

        assert!(storage.load().is_err());
    }

    #[test]
    fn when_load_invalid_json_it_returns_error() {
        let temp = TempFile::new("invalid_json");
        fs::write(&temp.0, "{not valid json").expect("Failed to write fixture");
        let storage = JsonStorage::new(temp.path_str());

        assert!(storage.load().is_err());
    }

    #[test]
    fn when_load_json_with_wrong_schema_it_returns_error() {
        let temp = TempFile::new("wrong_schema");
        fs::write(&temp.0, r#"{"unexpected": 123}"#).expect("Failed to write fixture");
        let storage = JsonStorage::new(temp.path_str());

        assert!(storage.load().is_err());
    }

    #[test]
    #[should_panic]
    fn when_save_to_invalid_path_it_panics() {
        let invalid_path = std::env::temp_dir()
            .join("mini_agend_non_existent_dir_12345")
            .join("contacts.json")
            .to_string_lossy()
            .into_owned();
        let storage = JsonStorage::new(invalid_path);

        let _ = storage.save(&sample_contacts());
    }
}
