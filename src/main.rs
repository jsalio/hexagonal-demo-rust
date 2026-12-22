mod application;
mod domain;
mod infrastructure;
mod presentation;
#[cfg(test)]
mod unit_test;

use std::env;
use std::io::{self, Write, stdout};

use crate::application::ports::contact_base::ContactRepositoryStore;
use crate::domain::error::StorageError;
use crate::infrastructure::storage::db::contact_store::SqliteContactStore;
use crate::infrastructure::storage::json_contact_store::JsonContactStore;

/// Builds the store chosen by `STORAGE`: `json` for the JSON file, anything else (or unset)
/// for SQLite. Only this function knows the concrete types.
fn create_store() -> Result<Box<dyn ContactRepositoryStore + Send>, StorageError> {
    const FILENAME: &str = "agenda.db";
    let store: Box<dyn ContactRepositoryStore + Send> = match env::var("STORAGE").as_deref() {
        Ok("json") => Box::new(JsonContactStore::new(FILENAME.to_string())),
        _ => Box::new(SqliteContactStore::new(FILENAME)?),
    };
    Ok(store)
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

    let store = match create_store() {
        Ok(store) => store,
        Err(e) => {
            println!("Error: {:?}", e);
            return;
        }
    };

    presentation::run(store);
}
