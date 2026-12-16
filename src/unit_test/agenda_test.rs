use crate::{
    contact::Contact,
    contract::contact_repository::AgendaRespository,
    enums::agenda_errors::AgendaError,
    storage::{agenda::Agenda, memory_storage},
};

const DEFAULT_MAIL: &str = "original@mail.com";
fn test_contact() -> Contact {
    Contact::new(
        String::from("Jorge"),
        String::from("Marin"),
        String::from(DEFAULT_MAIL),
    )
}

#[test]
fn when_create_agenda_it_has_zero_contacts() {
    let agenda = Agenda::new(Box::new(memory_storage::MemoryStorage::default())).unwrap();
    assert_eq!(agenda.count(), 0);
}

#[test]
fn when_add_one_contact_agenda_has_one_contact() {
    let mut agenda = match Agenda::new(Box::new(memory_storage::MemoryStorage::default())) {
        Ok(agenda) => agenda,
        Err(e) => panic!("Error: {:?}", e),
    };
    assert_eq!(agenda.add_contact(test_contact()), Ok(()));
    assert_eq!(agenda.count(), 1);
}

#[test]
fn when_try_to_add_same_contact_twice_it_return_an_error() {
    let mut agenda = match Agenda::new(Box::new(memory_storage::MemoryStorage::default())) {
        Ok(agenda) => agenda,
        Err(e) => panic!("Error: {:?}", e),
    };
    assert_eq!(agenda.add_contact(test_contact()), Ok(()));
    assert_eq!(agenda.count(), 1);
    assert_eq!(
        agenda.add_contact(test_contact()),
        Err(AgendaError::AlreadyExists)
    );
}

#[test]
fn when_try_to_edit_a_contact_that_does_not_exist_it_return_an_error() {
    let mut agenda = match Agenda::new(Box::new(memory_storage::MemoryStorage::default())) {
        Ok(agenda) => agenda,
        Err(e) => panic!("Error: {:?}", e),
    };
    assert_eq!(
        agenda.edit(
            "a",
            Contact::new(
                String::from("Jorge"),
                String::from("Marin"),
                String::from("jorgemarin@gmai"),
            )
        ),
        Err(AgendaError::NotFound)
    );
}

#[test]
fn when_try_to_edit_contact_with_incorrect_name_it_return_error() {
    let mut agenda = match Agenda::new(Box::new(memory_storage::MemoryStorage::default())) {
        Ok(agenda) => agenda,
        Err(e) => panic!("Error: {:?}", e),
    };
    assert_eq!(agenda.add_contact(test_contact()), Ok(()));
    assert_eq!(agenda.count(), 1);
    let contact_edit = Contact::new(
        String::from("Jorge Marin"),
        String::from("Marin"),
        String::from("jorgemarin@gmai"),
    );
    assert_eq!(
        agenda.edit("Jorge", contact_edit),
        Err(AgendaError::IncorrectData)
    );
    assert_eq!(agenda.count(), 1);
    assert_eq!(agenda.get_contact("Jorge").unwrap().email, DEFAULT_MAIL);
}

#[test]
fn when_try_to_create_contact_that_already_exists_return_an_error() {
    let mut agenda = match Agenda::new(Box::new(memory_storage::MemoryStorage::default())) {
        Ok(agenda) => agenda,
        Err(e) => panic!("Error: {:?}", e),
    };
    assert_eq!(agenda.add_contact(test_contact()), Ok(()));
    assert_eq!(agenda.count(), 1);
    assert_eq!(
        agenda.add_contact(test_contact()),
        Err(AgendaError::AlreadyExists)
    );
}

#[test]
fn when_edit_contact_correctly_it_return_ok() {
    let mut agenda = match Agenda::new(Box::new(memory_storage::MemoryStorage::default())) {
        Ok(agenda) => agenda,
        Err(e) => panic!("Error: {:?}", e),
    };
    assert_eq!(agenda.add_contact(test_contact()), Ok(()));
    assert_eq!(agenda.count(), 1);
    let contact_edit = Contact::new(
        String::from("Jorge"),
        String::from("Marin"),
        String::from("new@mail.com"),
    );
    assert_eq!(agenda.edit("Jorge", contact_edit.clone()), Ok(()));
    assert_eq!(
        agenda.get_contact("Jorge").unwrap().email,
        contact_edit.email
    );
    assert_eq!(agenda.count(), 1);
}

#[test]
fn when_remove_contact_correctly_it_return_ok() {
    let mut agenda = match Agenda::new(Box::new(memory_storage::MemoryStorage::default())) {
        Ok(agenda) => agenda,
        Err(e) => panic!("Error: {:?}", e),
    };
    assert_eq!(agenda.add_contact(test_contact()), Ok(()));
    assert_eq!(agenda.count(), 1);
    assert_eq!(agenda.remove_contact("Jorge"), Ok(()));
    assert_eq!(agenda.count(), 0);
}

#[test]
fn when_try_remove_contact_that_does_not_exist_it_return_an_error() {
    let mut agenda = match Agenda::new(Box::new(memory_storage::MemoryStorage::default())) {
        Ok(agenda) => agenda,
        Err(e) => panic!("Error: {:?}", e),
    };
    assert_eq!(agenda.add_contact(test_contact()), Ok(()));
    assert_eq!(agenda.count(), 1);
    assert_eq!(agenda.remove_contact("Jorgex"), Err(AgendaError::NotFound));
    assert_eq!(agenda.count(), 1);
}

#[test]
fn when_search_partial_name_it_returns_matching_contacts() {
    let mut agenda = Agenda::new(Box::new(memory_storage::MemoryStorage::default())).unwrap();
    for name in ["Ana", "Anabel", "Bob", "Mariana"] {
        agenda
            .add_contact(Contact::new(name.into(), "1".into(), "a@x.com".into()))
            .unwrap();
    }

    let found = agenda.search("AN");

    let names: Vec<&str> = found.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, vec!["Ana", "Anabel", "Mariana"]);
}

#[test]
fn when_search_has_no_match_it_returns_empty() {
    let agenda = Agenda::new(Box::new(memory_storage::MemoryStorage::default())).unwrap();

    assert!(agenda.search("zzz").is_empty());
}

#[test]
fn when_agenda_changes_after_search_the_results_are_a_snapshot() {
    let mut agenda = Agenda::new(Box::new(memory_storage::MemoryStorage::default())).unwrap();
    agenda.add_contact(test_contact()).unwrap();

    let found = agenda.search("jor");
    agenda.remove_contact("Jorge").unwrap(); // no compilaría con Vec<&Contact>

    assert_eq!(agenda.count(), 0);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "Jorge");
}
