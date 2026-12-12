use crate::{agenda::Agenda, contact::Contact, presentation::user_input::capture_user_input};

pub fn new_contact(agenda: &Agenda) -> Contact {
    print!("Enter your name: ");
    let name = capture_user_input();
    print!("Enter your phone number: ");
    let phone_number = capture_user_input();
    print!("Enter your email: ");
    let email = capture_user_input();
    Contact::new(name, phone_number, email)
}
