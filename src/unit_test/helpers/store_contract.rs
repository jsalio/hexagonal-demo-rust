//! Behaviour every contact store must have. Each function receives `open`, which opens a
//! store over the *same* storage every time it is called, so a test can also check what
//! a second instance (another process, in real life) sees. The tests of each adapter call
//! these functions, which keeps all adapters under the same rules.

use crate::application::ports::contact_base::ContactRepositoryStore;
use crate::domain::contact::Contact;
use crate::domain::error::AgendaError;

pub type Open<'a> = &'a dyn Fn() -> Box<dyn ContactRepositoryStore + Send>;

fn contact(name: &str, phone: &str) -> Contact {
    Contact::new(name.into(), phone.into(), format!("{name}@mail.com"))
}

fn store_with_ana_and_beto(open: Open) -> Box<dyn ContactRepositoryStore + Send> {
    let mut store = open();
    store.save(&contact("Ana", "111")).unwrap();
    store.save(&contact("Beto", "222")).unwrap();
    store
}

pub fn a_new_store_is_empty(open: Open) {
    assert_eq!(open().all(), Ok(vec![]));
}

pub fn saving_a_name_that_exists_returns_already_exists_and_keeps_the_first(open: Open) {
    let mut store = open();
    store.save(&contact("Ana", "111")).unwrap();

    assert_eq!(
        store.save(&contact("Ana", "999")),
        Err(AgendaError::AlreadyExists)
    );

    assert_eq!(store.all(), Ok(vec![contact("Ana", "111")]));
}

pub fn saved_contacts_come_back_in_insertion_order(open: Open) {
    let store = store_with_ana_and_beto(open);

    assert_eq!(
        store.all(),
        Ok(vec![contact("Ana", "111"), contact("Beto", "222")])
    );
}

pub fn update_replaces_the_phone_and_email_of_the_named_contact(open: Open) {
    let mut store = store_with_ana_and_beto(open);
    let updated = Contact::new("Ana".into(), "999".into(), "new@mail.com".into());

    assert_eq!(store.update(&updated), Ok(()));

    assert_eq!(store.all(), Ok(vec![updated, contact("Beto", "222")]));
}

pub fn update_of_an_unknown_name_is_not_found_and_changes_nothing(open: Open) {
    let mut store = store_with_ana_and_beto(open);

    assert_eq!(
        store.update(&contact("Luis", "999")),
        Err(AgendaError::NotFound)
    );

    assert_eq!(
        store.all(),
        Ok(vec![contact("Ana", "111"), contact("Beto", "222")])
    );
}

pub fn delete_one_removes_only_the_matching_contact(open: Open) {
    let mut store = store_with_ana_and_beto(open);

    assert_eq!(store.delete_one(&|c| c.name == "Ana"), Ok(()));

    assert_eq!(store.all(), Ok(vec![contact("Beto", "222")]));
}

pub fn delete_one_twice_removes_it_once_and_then_reports_not_found(open: Open) {
    let mut store = store_with_ana_and_beto(open);

    assert_eq!(store.delete_one(&|c| c.name == "Beto"), Ok(()));
    assert_eq!(
        store.delete_one(&|c| c.name == "Beto"),
        Err(AgendaError::NotFound)
    );

    assert_eq!(store.all(), Ok(vec![contact("Ana", "111")]));
}

pub fn delete_one_without_a_match_is_not_found(open: Open) {
    let mut store = store_with_ana_and_beto(open);

    assert_eq!(
        store.delete_one(&|c| c.name == "Luis"),
        Err(AgendaError::NotFound)
    );

    assert_eq!(store.count(&|_| true), Ok(2));
}

pub fn predicates_filter_find_count_and_check_existence(open: Open) {
    let store = store_with_ana_and_beto(open);

    assert_eq!(
        store.filter(&|c| c.phone_number == "222"),
        Ok(vec![contact("Beto", "222")])
    );
    assert_eq!(
        store.one(&|c| c.name == "Ana"),
        Ok(Some(contact("Ana", "111")))
    );
    assert_eq!(store.one(&|c| c.name == "Luis"), Ok(None));
    assert_eq!(store.exists(&|c| c.name == "Beto"), Ok(true));
    assert_eq!(store.exists(&|c| c.name == "Luis"), Ok(false));
    assert_eq!(store.count(&|_| true), Ok(2));
}

pub fn data_is_still_there_after_reopening(open: Open) {
    drop(store_with_ana_and_beto(open));

    assert_eq!(
        open().all(),
        Ok(vec![contact("Ana", "111"), contact("Beto", "222")])
    );
}

/// The reason the contract has no in-memory list: a change made through one instance must
/// be visible to the other, and neither may overwrite the other's contact.
pub fn changes_made_through_one_instance_are_seen_by_another(open: Open) {
    let mut first = open();
    let mut second = open();

    first.save(&contact("Ana", "111")).unwrap();
    assert_eq!(second.all(), Ok(vec![contact("Ana", "111")]));

    second.save(&contact("Beto", "222")).unwrap();

    let expected = Ok(vec![contact("Ana", "111"), contact("Beto", "222")]);
    assert_eq!(first.all(), expected);
    assert_eq!(second.all(), expected);
}
