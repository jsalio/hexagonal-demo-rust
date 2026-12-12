use crate::{
    contact::Contact, presentation::user_input::capture_user_input, storage::agenda::Agenda,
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
    let target_contact = Contact::new(name.clone(), phone_number, email);
    if let Err(err) = agenda.edit(&name, target_contact) {
        println!("Error: {err}");
        return;
    }
    if let Err(err) = agenda.save() {
        println!("Error saving contact: {err}");
        return;
    }
    println!("Contact edited successfully.");
}
