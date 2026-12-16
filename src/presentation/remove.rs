use crate::{
    contract::contact_repository::AgendaRespository, presentation::user_input::capture_user_input,
    storage::agenda::Agenda,
};

pub fn delete_contact(agenda: &mut Agenda) {
    print!("Enter the name of the contact to delete: ");
    let name = capture_user_input();
    if let Err(err) = agenda.remove_contact(&name) {
        println!("Error: {}", err);
        return;
    }
    println!("Contact deleted successfully.");
}
