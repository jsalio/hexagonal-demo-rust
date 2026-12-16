use crate::{
    contract::contact_repository::AgendaRespository,
    presentation::user_input::capture_user_input,
    storage::agenda::Agenda,
    use_case::contact::edit_contact::{EditContact, EditContactUseCase},
};

pub fn edit_contact(agenda: &mut Agenda) {
    print!("Enter the name of the contact to edit: ");
    let name = capture_user_input();
    if agenda.get_contact(&name).is_none() {
        println!("Contact not found");
        return;
    }
    print!("Enter the new phone number: ");
    let phone_number = capture_user_input();
    print!("Enter the new email: ");
    let email = capture_user_input();
    let mut use_case = EditContact::new(name, phone_number, email, agenda);
    match use_case.execute() {
        Ok(_) => println!("Contact edited successfully."),
        Err(err) => println!("{err}"),
    }
}
