mod application;
mod domain;
mod infrastructure;
mod presentation;
#[cfg(test)]
mod unit_test;

use std::env;
use std::io::{self, Write, stdout};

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

/// Loads `.env` (searched in the current directory and its parents) into the process
/// environment. Variables already set in the real environment win over the file, and a
/// missing file is fine; a file that cannot be parsed is reported instead of ignored.
fn load_env_file() {
    match dotenvy::dotenv() {
        Ok(_) => {}
        Err(dotenvy::Error::Io(error)) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => eprintln!("Warning: could not read the .env file: {error}"),
    }
}

fn main() {
    print!("\x1B[2J\x1B[1;1H");
    stdout().flush().expect("Failed to flush stdout");

    load_env_file();

    let agenda = match Agenda::new(create_storage()) {
        Ok(agenda) => agenda,
        Err(e) => {
            println!("Error: {:?}", e);
            return;
        }
    };

    presentation::run(agenda);
}
