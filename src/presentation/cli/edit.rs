use crate::{
    application::{
        ports::contact_base::ContactRepositoryStore,
        use_cases::contact::edit::{EditContact, EditContactUseCase},
    },
    presentation::cli::user_input::capture_user_input,
};

pub fn edit_contact(store: &mut dyn ContactRepositoryStore) {
    print!("Enter the name of the contact to edit: ");
    let name = capture_user_input();
    print!("Enter the new phone number: ");
    let phone_number = capture_user_input();
    print!("Enter the new email: ");
    let email = capture_user_input();
    let mut use_case = EditContact::new(name, phone_number, email, store);
    match use_case.execute() {
        Ok(_) => println!("Contact edited successfully."),
        Err(err) => println!("{err}"),
    }
}
