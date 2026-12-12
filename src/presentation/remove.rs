use crate::{agenda::Agenda, contact::Contact, presentation::user_input::capture_user_input};

pub fn delete_contact(agenda: &Agenda) -> Result<Contact, String> {
    print!("Enter the name of the contact to delete: ");
    let name = capture_user_input();
    if agenda.get_contact(&name).is_none() {
        return Err(String::from("Contact not found"));
    }

    Ok(Contact::new(name, "".to_string(), "".to_string()))
}
