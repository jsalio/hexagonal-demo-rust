use crate::{
    application::ports::contact_base::ContactRepositoryStore,
    domain::{contact::Contact, error::AgendaError},
};

/// Use case that finds contacts whose name contains a text, ignoring case.
///
/// Only reads the repository, so it holds a shared borrow: other readers can use
/// the repository at the same time.
pub struct SearchContacts<'a> {
    /// Text to look for inside contact names.
    query: String,
    /// Shared reference to the repository being searched.
    agenda_repository: &'a dyn ContactRepositoryStore,
}

/// Execution contract for the search-contacts use case.
pub trait SearchContactsUseCase {
    /// Returns independent copies of the contacts whose name contains the query.
    ///
    /// An empty query matches every contact.
    ///
    /// # Errors
    ///
    /// Returns [`AgendaError::Storage`] if the contacts cannot be read.
    fn execute(&self) -> Result<Vec<Contact>, AgendaError>;
}

impl<'a> SearchContacts<'a> {
    /// Creates a new [`SearchContacts`] use case for `query`.
    pub fn new(query: String, agenda_repository: &'a dyn ContactRepositoryStore) -> Self {
        SearchContacts {
            query,
            agenda_repository,
        }
    }
}

impl SearchContactsUseCase for SearchContacts<'_> {
    fn execute(&self) -> Result<Vec<Contact>, AgendaError> {
        let query = self.query.to_lowercase();
        self.agenda_repository
            .filter(&|contact| contact.name.to_lowercase().contains(&query))
    }
}
