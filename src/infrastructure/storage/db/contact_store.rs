use std::time::Duration;

use rusqlite::{Connection, ErrorCode, params};

use crate::application::ports::repository_base::{
    ErrorType, ReadOperations, RepositoryBase, WriteOperations,
};
use crate::domain::contact::Contact;
use crate::domain::error::{AgendaError, StorageError};

/// How long a statement waits for another process's lock before failing with "database is
/// locked". It is set explicitly instead of relying on rusqlite's own default (5 seconds).
const BUSY_TIMEOUT: Duration = Duration::from_secs(10);

/// Several processes (CLI, TUI, API) may open the same file. The store keeps nothing in
/// memory, so everything they must agree on is decided by the database itself.
pub struct SqliteContactStore {
    connection: Connection,
}

fn db_error(error: rusqlite::Error) -> StorageError {
    StorageError::Io(error.to_string())
}

/// Translates a failed write. A name that is already taken is a business outcome
/// (`AlreadyExists`), not a storage failure: this is what decides it atomically when two
/// processes create the same contact at once.
fn write_error(error: rusqlite::Error) -> AgendaError {
    match error.sqlite_error_code() {
        Some(ErrorCode::ConstraintViolation) => AgendaError::AlreadyExists,
        _ => db_error(error).into(),
    }
}

impl SqliteContactStore {
    /// Opens (creating it if needed) the database at `database_url`.
    ///
    /// - Waits up to [`BUSY_TIMEOUT`] for other processes' locks.
    /// - Switches the file to WAL mode (a persistent property of the file), so readers do not
    ///   block the writer and the writer does not block readers.
    /// - Makes contact names unique with an index, which also works on a database created
    ///   before the index existed. If that database already holds repeated names the index
    ///   cannot be created and this returns an [`StorageError::Io`] naming the problem: the
    ///   duplicates must be resolved by hand, nothing is deleted automatically.
    pub fn new(database_url: &str) -> Result<Self, StorageError> {
        let connection =
            Connection::open(database_url).map_err(|e| StorageError::Io(e.to_string()))?;
        connection.busy_timeout(BUSY_TIMEOUT).map_err(db_error)?;
        connection
            .pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))
            .map_err(db_error)?;
        connection
            .execute(
                "CREATE TABLE IF NOT EXISTS contacts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                phone_number TEXT NOT NULL,
                email TEXT NOT NULL
            )",
                [],
            )
            .map_err(db_error)?;
        connection
            .execute(
                "CREATE UNIQUE INDEX IF NOT EXISTS contacts_name_unique ON contacts (name)",
                [],
            )
            .map_err(|e| {
                StorageError::Io(format!(
                    "cannot enforce unique contact names (does the database already hold repeated names?): {e}"
                ))
            })?;
        Ok(Self { connection })
    }

    #[cfg(test)]
    pub fn busy_timeout_milliseconds(&self) -> i64 {
        self.connection
            .query_row("PRAGMA busy_timeout", [], |row| row.get(0))
            .unwrap()
    }

    fn query_rows(&self) -> rusqlite::Result<Vec<(i64, Contact)>> {
        let mut stmt = self
            .connection
            .prepare("SELECT id, name, phone_number, email FROM contacts ORDER BY id")?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get(0)?,
                Contact::new(row.get(1)?, row.get(2)?, row.get(3)?),
            ))
        })?;
        rows.collect()
    }

    /// Deletes the contact called `name`. Contacts are identified by name (it is unique by
    /// business rule), not by `id`: a `Contact` read back through the contract does not carry
    /// the row id.
    fn delete_by_name(&self, name: &str) -> Result<(), AgendaError> {
        let deleted = self
            .connection
            .execute("DELETE FROM contacts WHERE name = ?1", params![name])
            .map_err(db_error)?;
        if deleted == 0 {
            return Err(AgendaError::NotFound);
        }
        Ok(())
    }
}

impl ErrorType for SqliteContactStore {
    type Error = AgendaError;
}

impl ReadOperations<Contact> for SqliteContactStore {
    fn all(&self) -> Result<Vec<Contact>, AgendaError> {
        Ok(self
            .query_rows()
            .map_err(db_error)?
            .into_iter()
            .map(|(_, c)| c)
            .collect())
    }

    fn filter(&self, pred: &dyn Fn(&Contact) -> bool) -> Result<Vec<Contact>, AgendaError> {
        Ok(self.all()?.into_iter().filter(pred).collect())
    }

    fn one(&self, pred: &dyn Fn(&Contact) -> bool) -> Result<Option<Contact>, AgendaError> {
        Ok(self.all()?.into_iter().find(|c| pred(c)))
    }

    fn exists(&self, pred: &dyn Fn(&Contact) -> bool) -> Result<bool, AgendaError> {
        Ok(self.all()?.iter().any(pred))
    }

    fn count(&self, pred: &dyn Fn(&Contact) -> bool) -> Result<usize, AgendaError> {
        Ok(self.all()?.iter().filter(|c| pred(c)).count())
    }
}

impl WriteOperations<Contact> for SqliteContactStore {
    fn save(&mut self, entity: &Contact) -> Result<(), Self::Error> {
        self.connection
            .execute(
                "INSERT INTO contacts (name, phone_number, email) VALUES (?1, ?2, ?3)",
                params![entity.name, entity.phone_number, entity.email],
            )
            .map(|_| ())
            .map_err(write_error)
    }

    fn delete_one(&mut self, pred: &dyn Fn(&Contact) -> bool) -> Result<(), AgendaError> {
        let name = self.one(pred)?.ok_or(AgendaError::NotFound)?.name;
        self.delete_by_name(&name)
    }

    /// Replaces the phone and email of the contact called `entity.name`; the name itself
    /// identifies the contact and is never changed.
    fn update(&mut self, entity: &Contact) -> Result<(), Self::Error> {
        let updated = self
            .connection
            .execute(
                "UPDATE contacts SET phone_number = ?2, email = ?3 WHERE name = ?1",
                params![entity.name, entity.phone_number, entity.email],
            )
            .map_err(db_error)?;
        if updated == 0 {
            return Err(AgendaError::NotFound);
        }
        Ok(())
    }
}

impl RepositoryBase<Contact> for SqliteContactStore {}
