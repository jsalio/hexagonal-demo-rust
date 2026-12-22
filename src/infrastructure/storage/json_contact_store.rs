use crate::application::ports::repository_base::{
    ErrorType, ReadOperations, RepositoryBase, WriteOperations,
};
use crate::application::ports::storage::IStorage;
use crate::domain::contact::Contact;
use crate::domain::error::{AgendaError, StorageError};
use crate::infrastructure::storage::json_storage::JsonStorage;

/// JSON-file adapter for the contact contract.
///
/// Every operation reads the file, applies the change and writes the whole file back
/// (through [`JsonStorage`], which writes to a temporary file and renames it, so a crash
/// never leaves a half-written file). Nothing is kept in memory between operations, so
/// another process's changes are seen by the next operation. There is no file lock yet:
/// two processes writing at the same instant can still overwrite each other.
pub struct JsonContactStore {
    file: JsonStorage,
}

impl JsonContactStore {
    pub fn new(file_path: String) -> Self {
        Self {
            file: JsonStorage::new(file_path),
        }
    }

    /// Reads every contact. A file that does not exist yet means "no contacts".
    fn read(&self) -> Result<Vec<Contact>, AgendaError> {
        match IStorage::load(&self.file) {
            Ok(contacts) => Ok(contacts),
            Err(StorageError::NotFound) => Ok(Vec::new()),
            Err(error) => Err(error.into()),
        }
    }

    fn write(&self, contacts: &[Contact]) -> Result<(), AgendaError> {
        Ok(IStorage::save(&self.file, contacts)?)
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
