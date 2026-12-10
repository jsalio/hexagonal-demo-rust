mod agenda_test {
    use crate::{agenda::Agenda, contact::Contact, enums::agenda_errors::AgendaError};

    #[test]
    fn when_create_agenda_it_has_zero_contacts() {
        let agenda = Agenda::new();
        assert_eq!(agenda.count(), 0);
    }

    #[test]
    fn when_add_one_contact_agenda_has_one_contact() {
        let mut agenda = Agenda::new();
        let contact = Contact::new(
            String::from("Jorge"),
            String::from("Marin"),
            String::from("jorgemarin@gmai"),
        );
        assert_eq!(agenda.add_contact(contact), Ok(()));
        assert_eq!(agenda.count(), 1);
    }

    #[test]
    fn when_try_to_add_same_contact_twice_it_return_an_error() {
        let mut agenda = Agenda::new();
        let contact = Contact::new(
            String::from("Jorge"),
            String::from("Marin"),
            String::from("jorgemarin@gmai"),
        );
        assert_eq!(agenda.add_contact(contact.clone()), Ok(()));
        assert_eq!(agenda.count(), 1);
        assert_eq!(agenda.add_contact(contact), Err(AgendaError::AlreadyExists));
    }

    #[test]
    fn when_try_to_edit_a_contact_that_does_not_exist_it_return_an_error() {
        let mut agenda = Agenda::new();
        assert_eq!(
            agenda.edit(
                "a".to_string(),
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
        let mut agenda = Agenda::new();
        let contact = Contact::new(
            String::from("Jorge"),
            String::from("Marin"),
            String::from("jorgemarin@gmai"),
        );
        assert_eq!(agenda.add_contact(contact), Ok(()));
        assert_eq!(agenda.count(), 1);
        let contact_edit = Contact::new(
            String::from("Jorge Marin"),
            String::from("Marin"),
            String::from("jorgemarin@gmai"),
        );
        assert_eq!(
            agenda.edit("Jorge".to_string(), contact_edit),
            Err(AgendaError::IncorrectData)
        );
    }

    #[test]
    fn when_edit_contact_correctly_it_return_ok() {
        let mut agenda = Agenda::new();
        let contact = Contact::new(
            String::from("Jorge"),
            String::from("Marin"),
            String::from("jorgemarin@gmai"),
        );
        assert_eq!(agenda.add_contact(contact), Ok(()));
        assert_eq!(agenda.count(), 1);
        let contact_edit = Contact::new(
            String::from("Jorge"),
            String::from("Marin"),
            String::from("[EMAIL_ADDRESS]"),
        );
        assert_eq!(agenda.edit("Jorge".to_string(), contact_edit), Ok(()));
        assert_eq!(agenda.count(), 1);
    }
}
