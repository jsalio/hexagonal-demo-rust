use crate::{
    application::ports::repository_base::{
        ErrorType, ReadOperations, RepositoryBase, WriteOperations,
    },
    domain::{
        contact::Contact,
        error::{AgendaError, StorageError},
    },
};

#[derive(Default)]
pub struct StubStorage {
    pub contacts: Vec<Contact>, // antes `initial`; ahora es también el estado final
    pub read_error: Option<StorageError>, // antes `load_error`
    pub write_error: Option<StorageError>, // antes `save_error`
}

impl ErrorType for StubStorage {
    type Error = AgendaError;
}

impl StubStorage {
    fn readable(&self) -> Result<&[Contact], AgendaError> {
        match &self.read_error {
            Some(error) => Err(error.clone().into()),
            None => Ok(&self.contacts),
        }
    }
    fn writable(&mut self) -> Result<&mut Vec<Contact>, AgendaError> {
        match &self.write_error {
            Some(error) => Err(error.clone().into()),
            None => Ok(&mut self.contacts),
        }
    }
}

impl ReadOperations<Contact> for StubStorage {
    fn all(&self) -> Result<Vec<Contact>, AgendaError> {
        Ok(self.readable()?.to_vec())
    }
    fn filter(&self, pred: &dyn Fn(&Contact) -> bool) -> Result<Vec<Contact>, AgendaError> {
        Ok(self
            .readable()?
            .iter()
            .filter(|c| pred(c))
            .cloned()
            .collect())
    }
    fn one(&self, pred: &dyn Fn(&Contact) -> bool) -> Result<Option<Contact>, AgendaError> {
        Ok(self.readable()?.iter().find(|c| pred(c)).cloned())
    }
    fn exists(&self, pred: &dyn Fn(&Contact) -> bool) -> Result<bool, AgendaError> {
        Ok(self.readable()?.iter().any(pred))
    }
    fn count(&self, pred: &dyn Fn(&Contact) -> bool) -> Result<usize, AgendaError> {
        Ok(self.readable()?.iter().filter(|c| pred(c)).count())
    }
}
impl WriteOperations<Contact> for StubStorage {
    fn save(&mut self, entity: &Contact) -> Result<(), AgendaError> {
        self.writable()?.push(entity.clone());
        Ok(())
    }
    fn update(&mut self, entity: &Contact) -> Result<(), AgendaError> {
        let slot = self
            .writable()?
            .iter_mut()
            .find(|c| c.name == entity.name)
            .ok_or(AgendaError::NotFound)?;
        *slot = entity.clone();
        Ok(())
    }
    fn delete(&mut self, entity: &Contact) -> Result<(), AgendaError> {
        self.delete_one(&|c| c.name == entity.name)
    }
    fn delete_one(&mut self, pred: &dyn Fn(&Contact) -> bool) -> Result<(), AgendaError> {
        let contacts = self.writable()?;
        let idx = contacts
            .iter()
            .position(pred)
            .ok_or(AgendaError::NotFound)?;
        contacts.remove(idx);
        Ok(())
    }
    fn clear(&mut self) -> Result<(), AgendaError> {
        self.writable()?.clear();
        Ok(())
    }
}
impl RepositoryBase<Contact> for StubStorage {}
