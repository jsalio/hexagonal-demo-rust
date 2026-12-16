use crate::{
    presentation::user_input::capture_user_input,
    storage::agenda::Agenda,
    use_case::contact::remove_contact::{RemoveContact, RemoveContactUseCase},
};

pub fn delete_contact(agenda: &mut Agenda) {
    print!("Enter the name of the contact to delete: ");
    let name = capture_user_input();
    let mut use_case = RemoveContact::new(name, agenda);
    match use_case.execute() {
        Ok(()) => println!("Contact deleted successfully."),
        Err(err) => println!("{err}"),
    }
}
