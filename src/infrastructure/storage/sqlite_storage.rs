use std::cell::RefCell;

use rusqlite::{Connection, params};

use crate::{
    application::ports::storage::IStorage, domain::contact::Contact, domain::error::StorageError,
};

pub struct SqliteStorage {
    connection: RefCell<Connection>,
}

fn db_error(error: rusqlite::Error) -> StorageError {
    StorageError::Io(error.to_string())
}

impl SqliteStorage {
    pub fn new(path: &str) -> Result<Self, StorageError> {
        let conn = Connection::open(path).map_err(db_error)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS contacts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                phone_number TEXT NOT NULL,
                email TEXT NOT NULL
            )",
            [],
        )
        .map_err(db_error)?;
        Ok(Self {
            connection: RefCell::new(conn),
        })
    }
}

impl IStorage for SqliteStorage {
    fn save(&self, contacts: &[crate::domain::contact::Contact]) -> Result<(), StorageError> {
        let mut connection = self.connection.borrow_mut();
        let tx = connection.transaction().map_err(db_error)?;
        tx.execute("DELETE FROM contacts", []).map_err(db_error)?;
        for c in contacts {
            tx.execute(
                "INSERT INTO contacts (name, phone_number, email) VALUES (?1, ?2, ?3)",
                params![c.name, c.phone_number, c.email],
            )
            .map_err(db_error)?;
        }
        tx.commit().map_err(db_error)
    }

    fn load(&self) -> Result<Vec<crate::domain::contact::Contact>, StorageError> {
        let connection = self.connection.borrow();
        let mut stmt = connection
            .prepare("SELECT name, phone_number, email FROM contacts ORDER BY id")
            .map_err(db_error)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Contact::new(row.get(0)?, row.get(1)?, row.get(2)?))
            })
            .map_err(db_error)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(db_error)
    }
}
