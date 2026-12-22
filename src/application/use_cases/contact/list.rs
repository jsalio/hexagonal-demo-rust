use crate::{
    application::ports::contact_base::ContactRepositoryStore,
    domain::{contact::Contact, error::AgendaError},
};

/// Use case that lists every contact in a [`ContactRepositoryStore`].
///
/// Only reads the repository, so it holds a shared borrow.
pub struct ListContacts<'a> {
    /// Shared reference to the repository being listed.
    agenda_repository: &'a dyn ContactRepositoryStore,
}

/// Execution contract for the list-contacts use case.
pub trait ListContactsUseCase {
    /// Returns every contact, in insertion order.
    ///
    /// # Errors
    ///
    /// Returns [`AgendaError::Storage`] if the contacts cannot be read.
    fn execute(&self) -> Result<Vec<Contact>, AgendaError>;
}

impl<'a> ListContacts<'a> {
    /// Creates a new [`ListContacts`] use case.
    pub fn new(agenda_repository: &'a dyn ContactRepositoryStore) -> Self {
        ListContacts { agenda_repository }
    }
}

impl ListContactsUseCase for ListContacts<'_> {
    fn execute(&self) -> Result<Vec<Contact>, AgendaError> {
        self.agenda_repository.all()
    }
}
