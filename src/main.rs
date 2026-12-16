mod application;
mod domain;
mod infrastructure;
mod presentation;
#[cfg(test)]
mod unit_test;

use std::env;
use std::io::{Write, stdout};

use crate::application::ports::storage::IStorage;
use crate::infrastructure::repository::agenda::Agenda;
use crate::infrastructure::storage::json_storage::JsonStorage;
use crate::infrastructure::storage::sqlite_storage::SqliteStorage;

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

    presentation::cli::run(&mut agenda);
}
