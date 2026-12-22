use rusqlite::{Connection, params};

use crate::application::ports::repository_base::{
    ErrorType, ReadOperations, RepositoryBase, WriteOperations,
};
use crate::domain::contact::Contact;
use crate::domain::error::{AgendaError, StorageError};

pub struct SqliteContactStore {
    connection: Connection,
}

fn db_error(error: rusqlite::Error) -> StorageError {
    StorageError::Io(error.to_string())
}

impl SqliteContactStore {
    pub fn new(database_url: &str) -> Result<Self, StorageError> {
        let connection =
            Connection::open(database_url).map_err(|e| StorageError::Io(e.to_string()))?;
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
        Ok(Self { connection })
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
        Ok(self
            .connection
            .execute(
                "INSERT INTO contacts (name, phone_number, email) VALUES (?1, ?2, ?3)",
                params![entity.name, entity.phone_number, entity.email],
            )
            .map(|_| ())
            .map_err(db_error)?)
    }

    fn delete(&mut self, entity: &Contact) -> Result<(), Self::Error> {
        self.delete_by_name(&entity.name)
    }

    fn delete_one(&mut self, pred: &dyn Fn(&Contact) -> bool) -> Result<(), AgendaError> {
        let name = self.one(pred)?.ok_or(AgendaError::NotFound)?.name;
        self.delete_by_name(&name)
    }

    fn clear(&mut self) -> Result<(), AgendaError> {
        self.connection
            .execute("DELETE FROM contacts", [])
            .map(|_| ())
            .map_err(db_error)?;
        Ok(())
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
