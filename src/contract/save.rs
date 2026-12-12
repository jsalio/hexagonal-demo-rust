use crate::{contact::Contact, enums::agenda_errors::StorageError};

/// Persistence contract for storing and retrieving contacts.
///
/// Implementations can target different backends (for example, JSON files or
/// in-memory storage) while keeping [`Agenda`](crate::agenda::Agenda) decoupled
/// from storage details.
pub trait IStorage {
    /// Saves the given slice of [`Contact`] items to the storage backend,
    /// replacing any previously persisted data.
    ///
    /// # Errors
    ///
    /// Returns an `Err` with a descriptive message if serialization or writing
    /// to the underlying storage fails.
    fn save(&self, contacts: &[Contact]) -> Result<(), StorageError>;

    /// Loads all [`Contact`] items from the storage backend.
    ///
    /// # Errors
    ///
    /// Returns an `Err` with a descriptive message if reading from or
    /// deserializing the underlying storage fails.
    fn load(&self) -> Result<Vec<Contact>, StorageError>;
}
