mod agenda;
mod contact;
mod enums;
mod storage;

#[cfg(test)]
mod unit_test;

use agenda::Agenda;
use contact::Contact;
use std::io::{Write, stdout};
use storage::json_storage::JsonStorage;

fn capture_user_input() -> String {
    stdout().flush().expect("Failed to flush stdout");
    let mut user_input = String::new();
    std::io::stdin()
        .read_line(&mut user_input)
        .expect("Failed to read line");
    user_input.trim().to_string()
}

fn find_contact(agenda: &Agenda) -> Result<Contact, String> {
    print!("Enter the name of the contact to find: ");
    let name = capture_user_input();
    let contact = agenda.get_contact(&name);
    if let Some(contact) = contact {
        return Ok(contact.clone());
    }
    Err(String::from("Contact not found"))
}

fn new_contact() -> Contact {
    print!("Enter your name: ");
    let name = capture_user_input();
    print!("Enter your phone number: ");
    let phone_number = capture_user_input();
    print!("Enter your email: ");
    let email = capture_user_input();
    Contact::new(name, phone_number, email)
}

fn edit_contact(agenda: &Agenda) -> Result<Contact, String> {
    print!("Enter the name of the contact to edit: ");
    let name = capture_user_input();
    if agenda.get_contact(&name).is_none() {
        return Err(String::from("Contact not found"));
    }
    print!("Enter the new phone number: ");
    let phone_number = capture_user_input();
    print!("Enter the new email: ");
    let email = capture_user_input();
    Ok(Contact::new(name, phone_number, email))
}

fn delete_contact(agenda: &Agenda) -> Result<Contact, String> {
    print!("Enter the name of the contact to delete: ");
    let name = capture_user_input();
    if agenda.get_contact(&name).is_none() {
        return Err(String::from("Contact not found"));
    }

    Ok(Contact::new(name, "".to_string(), "".to_string()))
}

fn load_contact() -> Option<Agenda> {
    let storage = JsonStorage::new("contacts.json".to_string());
    match storage.load() {
        Ok(contacts) => Some(Agenda::from_data_source(Some(contacts))),
        Err(_) => None,
    }
}

fn main() {
    const ZERO: usize = 0;
    print!("\x1B[2J\x1B[1;1H");
    stdout().flush().expect("Failed to flush stdout");
    // let mut agenda = Agenda::new(None);
    let storage = JsonStorage::new("contacts.json".to_string());
    let mut agenda = match load_contact() {
        Some(agenda) => agenda,
        None => Agenda::new(),
    };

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
            "4" => {
                if agenda.count() > ZERO {
                    agenda.show_contact_list();
                } else {
                    println!("Empty agenda");
                }
            }
            "5" => match find_contact(&agenda) {
                Ok(contact) => {
                    println!("Contact found: {:?}", contact);
                }
                Err(err) => {
                    println!("Error: {}", err);
                }
            },
            "6" => {
                if storage.save(&agenda.raw()).is_some() {
                    println!("Error: Could not save contacts");
                }
                break;
            }
            _ => {
                println!("empty");
            }
        }
    }
}
