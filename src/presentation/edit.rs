use crate::{agenda::Agenda, contact::Contact, presentation::user_input::capture_user_input};

pub fn edit_contact(agenda: &Agenda) -> Result<Contact, String> {
    print!("Enter the name of the contact to edit: ");
    let name = capture_user_input();
    if agenda.get_contact(&name).is_none() {
        return Err(String::from("Contact not found"));
    }
    print!("Enter the new phone number: ");
    let phone_number = capture_user_input();
    print!("Enter the new email: ");
    let email = capture_user_input();
    Ok(Contact::new(name, phone_number, email))
}
