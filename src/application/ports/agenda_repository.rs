use crate::{domain::contact::Contact, domain::error::AgendaError};

/// Repository contract for managing and querying agenda [`Contact`] records.
///
/// Decouples use cases from concrete storage-backed implementations such as
/// [`Agenda`](crate::infrastructure::repository::agenda::Agenda).
pub trait AgendaRespository {
    /// Adds a new [`Contact`] to the repository.
    ///
    /// # Errors
    ///
    /// Returns [`AgendaError::AlreadyExists`] if a contact with the same name
    /// already exists, or [`AgendaError::Storage`] if persisting the change fails.
    fn add_contact(&mut self, contact: Contact) -> Result<(), AgendaError>;

    /// Removes the contact with the given `name` from the repository.
    ///
    /// # Errors
    ///
    /// Returns [`AgendaError::NotFound`] if no contact matches `name`, or
    /// [`AgendaError::Storage`] if persisting the change fails.
    fn remove_contact(&mut self, name: &str) -> Result<(), AgendaError>;

    /// Replaces the existing contact identified by `name` with `updated`.
    ///
    /// # Errors
    ///
    /// Returns [`AgendaError::NotFound`] if no contact matches `name`,
    /// [`AgendaError::IncorrectData`] if `updated.name` differs from `name`, or
    /// [`AgendaError::Storage`] if persisting the change fails.
    fn edit(&mut self, name: &str, updated: Contact) -> Result<(), AgendaError>;

    /// Returns a reference to the [`Contact`] matching `name`, if it exists.
    fn get_contact(&self, name: &str) -> Option<&Contact>;

    /// Returns a slice containing all [`Contact`] records in the repository.
    fn contacts(&self) -> &[Contact];

    /// Returns the total number of contacts currently stored.
    fn count(&self) -> usize;

    /// Searches for contacts whose name contains `query` (case-insensitive)
    /// and returns owned clones of the matching records.
    fn search(&self, query: &str) -> Vec<Contact>;

    /// Returns the internal position of the contact matching `name`, if present.
    fn get_idx(&self, name: &str) -> Option<usize>;

    /// Returns true if a contact with the given `name` exists in the repository.
    fn exists(&self, name: &str) -> bool;
}
