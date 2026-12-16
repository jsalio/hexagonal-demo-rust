use crate::{
    application::{
        ports::agenda_repository::AgendaRespository,
        use_cases::contact::remove::{RemoveContact, RemoveContactUseCase},
    },
    presentation::cli::user_input::capture_user_input,
};

pub fn delete_contact(agenda: &mut dyn AgendaRespository) {
    print!("Enter the name of the contact to delete: ");
    let name = capture_user_input();
    let mut use_case = RemoveContact::new(name, agenda);
    match use_case.execute() {
        Ok(()) => println!("Contact deleted successfully."),
        Err(err) => println!("{err}"),
    }
}
