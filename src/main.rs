mod agenda;
mod contact;
mod enums;
mod presentation;
mod storage;
#[cfg(test)]
mod unit_test;

use agenda::Agenda;
use presentation::add::new_contact;
use presentation::edit::edit_contact;
use presentation::list::display_list_all_contacts;
use presentation::query::find_contact;
use presentation::remove::delete_contact;
use presentation::user_input::capture_user_input;
use std::io::{Write, stdout};
use storage::json_storage::JsonStorage;

fn main() {
    const FILENAME: &str = "data.json";
    print!("\x1B[2J\x1B[1;1H");
    stdout().flush().expect("Failed to flush stdout");

    let mut agenda = Agenda::new(Box::new(JsonStorage::new(FILENAME.to_string())));

    loop {
        print!(
            "Agenda V0.1 (total contacts {}) \n1.Add contact\n2.Edit contact\n3.Delete contact\n4.Show contact list\n5.Search contact\n6.Exit\nEnter your option: ",
            agenda.count()
        );
        stdout().flush().expect("Failed to flush stdout");
        let user_input = capture_user_input();
        match user_input.as_str() {
            "1" => {
                if let Err(err) = agenda.add_contact(new_contact()) {
                    println!("Error: {}", err);
                }
            }
            "2" => {
                let contact_to_update = edit_contact(&agenda);
                if let Ok(contact) = contact_to_update {
                    if let Err(err) = agenda.edit(&contact.name, contact.clone()) {
                        println!("Error: {}", err);
                    }
                } else {
                    println!("Error: {}", contact_to_update.err().unwrap());
                }
            }
            "3" => {
                let contact_target = delete_contact(&agenda);
                if let Err(err) = contact_target.clone() {
                    println!("Error: {}", err);
                    continue;
                }
                let contact = contact_target.unwrap();
                if let Err(err) = agenda.remove_contact(&contact.name) {
                    println!("Error: {}", err);
                }
            }
            "4" => display_list_all_contacts(&agenda),
            "5" => match find_contact(&agenda) {
                Ok(contact) => {
                    println!("Contact found: {:?}", contact);
                }
                Err(err) => {
                    println!("Error: {}", err);
                }
            },
            "6" => match agenda.save() {
                Ok(_) => break,
                Err(err) => println!("Error: {}", err),
            },
            _ => {
                println!("empty");
            }
        }
    }
}
