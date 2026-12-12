use crate::{
    contact::Contact, presentation::user_input::capture_user_input, storage::agenda::Agenda,
};

pub fn new_contact(agenda: &mut Agenda) {
    print!("Enter your name: ");
    let name = capture_user_input();
    print!("Enter your phone number: ");
    let phone_number = capture_user_input();
    print!("Enter your email: ");
    let email = capture_user_input();
    match agenda.add_contact(Contact::new(name, phone_number, email)) {
        Ok(_) => {
            println!("Contact added successfully.");
            if let Err(err) = agenda.save() {
                println!("Error saving contact: {err}");
            }
        }
        Err(err) => println!("{err}"),
    }
}
