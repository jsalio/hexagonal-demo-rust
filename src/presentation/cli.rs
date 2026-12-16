use std::io::{Write, stdout};

use crate::application::ports::agenda_repository::AgendaRespository;
use crate::infrastructure::repository::agenda::Agenda;
use crate::presentation::{
    add::new_contact, edit::edit_contact, list::display_list_all_contacts, remove::delete_contact,
    search::find_contact, user_input::capture_user_input,
};

pub fn run(agenda: &mut Agenda) {
    loop {
        print!(
            "Agenda V0.1 (total contacts {}) \n1.Add contact\n2.Edit contact\n3.Delete contact\n4.Show contact list\n5.Search contact\n6.Exit\nEnter your option: ",
            agenda.count()
        );
        stdout().flush().expect("Failed to flush stdout");
        let user_input = capture_user_input();
        match user_input.as_str() {
            "1" => new_contact(agenda),
            "2" => edit_contact(agenda),
            "3" => delete_contact(agenda),
            "4" => display_list_all_contacts(agenda),
            "5" => find_contact(agenda),
            "6" => {
                println!("!!Adios!!");
                break;
            }
            _ => {
                println!("Opcion no valida.");
            }
        }
    }
}
