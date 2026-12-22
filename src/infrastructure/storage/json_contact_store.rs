use std::fs::{self, File};
use std::io;

use crate::application::ports::repository_base::{
    ErrorType, ReadOperations, RepositoryBase, WriteOperations,
};
use crate::domain::contact::Contact;
use crate::domain::error::{AgendaError, StorageError};

/// JSON-file adapter for the contact contract.
///
/// Every operation reads the file, applies the change and writes the whole file back. The
/// file is written to a temporary one that is then renamed over it, so a crash never leaves
/// a half-written file. Nothing is kept in memory between operations, so another process's
/// changes are seen by the next operation. There is no file lock yet: two processes writing
/// at the same instant can still overwrite each other.
pub struct JsonContactStore {
    file_path: String,
}

fn io_error(error: io::Error) -> StorageError {
    StorageError::Io(error.to_string())
}

/// Writes `data` to `path` and forces it to disk before returning.
fn write_to_file(path: &str, data: &[Contact]) -> Result<(), StorageError> {
    let mut file = File::create(path).map_err(io_error)?;
    serde_json::to_writer_pretty(&mut file, data).map_err(|e| StorageError::Io(e.to_string()))?;
    file.sync_all().map_err(io_error)
}

impl JsonContactStore {
    pub fn new(file_path: String) -> Self {
        Self { file_path }
    }

    /// Reads every contact. A file that does not exist yet means "no contacts"; one that
    /// exists but is not a valid list of contacts is a [`StorageError::FormatError`].
    fn read(&self) -> Result<Vec<Contact>, AgendaError> {
        let file = match File::open(&self.file_path) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(io_error(e).into()),
        };
        serde_json::from_reader(file).map_err(|e| StorageError::FormatError(e.to_string()).into())
    }

    /// Replaces the file's contents; if anything fails the original file is left untouched.
    fn write(&self, contacts: &[Contact]) -> Result<(), AgendaError> {
        let tmp_path = format!("{}.tmp", self.file_path);
        let result = write_to_file(&tmp_path, contacts)
            .and_then(|_| fs::rename(&tmp_path, &self.file_path).map_err(io_error));
        if result.is_err() {
            let _ = fs::remove_file(&tmp_path);
        }
        Ok(result?)
    }
}

impl ErrorType for JsonContactStore {
    type Error = AgendaError;
}

impl ReadOperations<Contact> for JsonContactStore {
    fn all(&self) -> Result<Vec<Contact>, AgendaError> {
        self.read()
    }

    fn filter(&self, pred: &dyn Fn(&Contact) -> bool) -> Result<Vec<Contact>, AgendaError> {
        Ok(self.read()?.into_iter().filter(pred).collect())
    }

    fn one(&self, pred: &dyn Fn(&Contact) -> bool) -> Result<Option<Contact>, AgendaError> {
        Ok(self.read()?.into_iter().find(pred))
    }

    fn exists(&self, pred: &dyn Fn(&Contact) -> bool) -> Result<bool, AgendaError> {
        Ok(self.read()?.iter().any(pred))
    }

    fn count(&self, pred: &dyn Fn(&Contact) -> bool) -> Result<usize, AgendaError> {
        Ok(self.read()?.iter().filter(|c| pred(c)).count())
    }
}

impl WriteOperations<Contact> for JsonContactStore {
    fn save(&mut self, entity: &Contact) -> Result<(), AgendaError> {
        let mut contacts = self.read()?;
        contacts.push(entity.clone());
        self.write(&contacts)
    }

    /// Replaces the contact with the same name as `entity`.
    fn update(&mut self, entity: &Contact) -> Result<(), AgendaError> {
        let mut contacts = self.read()?;
        let slot = contacts
            .iter_mut()
            .find(|c| c.name == entity.name)
            .ok_or(AgendaError::NotFound)?;
        *slot = entity.clone();
        self.write(&contacts)
    }

    fn delete(&mut self, entity: &Contact) -> Result<(), AgendaError> {
        self.delete_one(&|c| c.name == entity.name)
    }

    fn delete_one(&mut self, pred: &dyn Fn(&Contact) -> bool) -> Result<(), AgendaError> {
        let mut contacts = self.read()?;
        let idx = contacts
            .iter()
            .position(pred)
            .ok_or(AgendaError::NotFound)?;
        contacts.remove(idx);
        self.write(&contacts)
    }

    fn clear(&mut self) -> Result<(), AgendaError> {
        self.write(&[])
    }
}

impl RepositoryBase<Contact> for JsonContactStore {}
