mod add;
mod edit;
mod list;
mod remove;
mod search;
mod user_input;

use std::io::{Write, stdout};

use crate::application::ports::contact_base::ContactRepositoryStore;
use add::new_contact;
use edit::edit_contact;
use list::display_list_all_contacts;
use remove::delete_contact;
use search::find_contact;
use user_input::capture_user_input;

pub fn run(store: &mut dyn ContactRepositoryStore) {
    loop {
        // If the storage cannot be read, the menu still opens and shows `?`; the action chosen
        // next reports the error itself.
        let total = store
            .count(&|_| true)
            .map_or_else(|_| "?".to_string(), |count| count.to_string());
        print!(
            "Agenda V0.1 (total contacts {}) \n1.Add contact\n2.Edit contact\n3.Delete contact\n4.Show contact list\n5.Search contact\n6.Exit\nEnter your option: ",
            total
        );
        stdout().flush().expect("Failed to flush stdout");
        let user_input = capture_user_input();
        match user_input.as_str() {
            "1" => new_contact(store),
            "2" => edit_contact(store),
            "3" => delete_contact(store),
            "4" => display_list_all_contacts(store),
            "5" => find_contact(store),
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
