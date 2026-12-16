mod contact;
mod contract;
mod enums;
mod presentation;
mod storage;
#[cfg(test)]
mod unit_test;
mod use_case;

use dotenvy::dotenv;
use presentation::add::new_contact;
use presentation::edit::edit_contact;
use presentation::list::display_list_all_contacts;
use presentation::query::find_contact;
use presentation::remove::delete_contact;
use presentation::user_input::capture_user_input;
use std::env;
use std::io::{Write, stdout};
use storage::agenda::Agenda;
use storage::json_storage::JsonStorage;

use crate::contract::contact_repository::AgendaRespository;
use crate::contract::save::IStorage;
use crate::storage::sqlite_storage::SqliteStorage;

fn create_storage() -> Box<dyn IStorage> {
    const FILENAME: &str = "agenda.db";
    let storage: Box<dyn IStorage> = match env::var("STORAGE").as_deref() {
        Ok("json") => Box::new(JsonStorage::new(FILENAME.to_string())),
        _ => Box::new(SqliteStorage::new(FILENAME).unwrap()),
    };
    storage
}

fn main() {
    print!("\x1B[2J\x1B[1;1H");
    stdout().flush().expect("Failed to flush stdout");

    let mut agenda = match Agenda::new(create_storage()) {
        Ok(agenda) => agenda,
        Err(e) => {
            println!("Error: {:?}", e);
            return;
        }
    };

    loop {
        print!(
            "Agenda V0.1 (total contacts {}) \n1.Add contact\n2.Edit contact\n3.Delete contact\n4.Show contact list\n5.Search contact\n6.Exit\nEnter your option: ",
            agenda.count()
        );
        stdout().flush().expect("Failed to flush stdout");
        let user_input = capture_user_input();
        match user_input.as_str() {
            "1" => new_contact(&mut agenda),
            "2" => edit_contact(&mut agenda),
            "3" => delete_contact(&mut agenda),
            "4" => display_list_all_contacts(&agenda),
            "5" => find_contact(&agenda),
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
