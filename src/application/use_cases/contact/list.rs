use crate::{application::ports::agenda_repository::AgendaRespository, domain::contact::Contact};

/// Use case that lists every contact in an [`AgendaRespository`].
///
/// Only reads the repository, so it holds a shared borrow.
pub struct ListContacts<'a> {
    /// Shared reference to the repository being listed.
    agenda_repository: &'a dyn AgendaRespository,
}

/// Execution contract for the list-contacts use case.
pub trait ListContactsUseCase {
    /// Returns every contact, in insertion order, without copying them.
    ///
    /// The returned slice borrows from the use case. Never fails.
    fn execute(&self) -> &[Contact];
}

impl<'a> ListContacts<'a> {
    /// Creates a new [`ListContacts`] use case.
    pub fn new(agenda_repository: &'a dyn AgendaRespository) -> Self {
        ListContacts { agenda_repository }
    }
}

impl ListContactsUseCase for ListContacts<'_> {
    fn execute(&self) -> &[Contact] {
        self.agenda_repository.contacts()
    }
}
