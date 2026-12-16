use crate::{domain::contact::Contact, domain::error::StorageError};

/// Persistence contract for storing and retrieving contacts.
///
/// Implementations can target different backends (for example, JSON files or
/// in-memory storage) while keeping [`Agenda`](crate::infrastructure::repository::agenda::Agenda) decoupled
/// from storage details.
pub trait IStorage: Send {
    /// Saves the given slice of [`Contact`] items to the storage backend,
    /// replacing any previously persisted data.
    ///
    /// # Errors
    ///
    /// Returns [`StorageError::Io`] if serializing or writing to the
    /// underlying storage fails.
    fn save(&self, contacts: &[Contact]) -> Result<(), StorageError>;

    /// Loads all [`Contact`] items from the storage backend.
    ///
    /// # Errors
    ///
    /// Returns [`StorageError::NotFound`] if nothing has been stored yet,
    /// [`StorageError::FormatError`] if the stored data is invalid, or
    /// [`StorageError::Io`] for any other read failure.
    fn load(&self) -> Result<Vec<Contact>, StorageError>;
}
