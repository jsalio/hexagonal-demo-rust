use crate::{agenda::Agenda, presentation::user_input::capture_user_input};

pub fn find_contact(agenda: &Agenda) {
    print!("Enter the name of the contact to find: ");
    let name = capture_user_input();
    let contact = agenda.get_contact(&name);
    if let Some(contact) = contact {
        println!("Contact found: {:?}", contact);
    } else {
        println!("Contact not found");
    }
}
