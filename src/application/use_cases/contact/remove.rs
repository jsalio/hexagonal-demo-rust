use crate::{application::ports::contact_base::ContactRepositoryStore, domain::error::AgendaError};

/// Use case that removes an existing contact from a [`ContactRepositoryStore`].
///
/// Holds an exclusive borrow of the repository for as long as the use case lives.
pub struct RemoveContact<'a> {
    /// Name of the contact to remove.
    name: String,
    /// Mutable reference to the repository the contact is removed from.
    agenda_repository: &'a mut dyn ContactRepositoryStore,
}

/// Execution contract for the remove-contact use case.
pub trait RemoveContactUseCase {
    /// Validates the name and removes the contact from the repository.
    ///
    /// # Errors
    ///
    /// Returns an `Err(AgendaError)` if the name is blank, the contact does not exist
    /// ([`AgendaError::NotFound`]), or the repository cannot store the change.
    fn execute(&mut self) -> Result<(), AgendaError>;
}

impl<'a> RemoveContact<'a> {
    /// Creates a new [`RemoveContact`] use case for the contact called `name`.
    pub fn new(name: String, agenda_repository: &'a mut dyn ContactRepositoryStore) -> Self {
        RemoveContact {
            name,
            agenda_repository,
        }
    }

    /// Checks that the name is not blank and that the contact exists.
    ///
    /// # Errors
    ///
    /// Returns [`AgendaError::NameIsEmpty`] or [`AgendaError::NotFound`].
    fn is_valid_request(&self) -> Result<(), AgendaError> {
        if self.name.trim().is_empty() {
            return Err(AgendaError::NameIsEmpty);
        }
        if !self
            .agenda_repository
            .exists(&|contact| contact.name == self.name)?
        {
            return Err(AgendaError::NotFound);
        }
        Ok(())
    }
}

impl RemoveContactUseCase for RemoveContact<'_> {
    fn execute(&mut self) -> Result<(), AgendaError> {
        self.is_valid_request()?;
        self.agenda_repository
            .delete_one(&|contact| contact.name == self.name)?;
        Ok(())
    }
}
