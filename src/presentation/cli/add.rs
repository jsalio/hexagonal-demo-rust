use crate::{
    application::{
        ports::agenda_repository::AgendaRespository,
        use_cases::contact::create::{CreateContact, CreateContactUseCase},
    },
    presentation::cli::user_input::capture_user_input,
};

pub fn new_contact(agenda: &mut dyn AgendaRespository) {
    print!("Enter your name: ");
    let name = capture_user_input();
    print!("Enter your phone number: ");
    let phone_number = capture_user_input();
    print!("Enter your email: ");
    let email = capture_user_input();
    let mut use_case = CreateContact::new(name, phone_number, email, agenda);
    match use_case.execute() {
        Ok(_) => println!("Contact added successfully."),
        Err(err) => println!("{err}"),
    }
}
