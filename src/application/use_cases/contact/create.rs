//! Use case for creating and storing a new contact.
use crate::application::ports::contact_base::ContactRepositoryStore;
use crate::domain::contact::Contact;
use crate::domain::error::AgendaError;

/// Use case that validates and registers a new [`Contact`] in a [`ContactRepositoryStore`].
pub struct CreateContact<'a> {
    /// Contact constructed from the input data.
    contact: Contact,
    /// Mutable reference to the repository where the contact will be stored.
    agenda_repository: &'a mut dyn ContactRepositoryStore,
}

/// Execution contract for the create-contact use case.
pub trait CreateContactUseCase {
    /// Validates the contact data, adds it to the repository, and returns the created [`Contact`].
    ///
    /// # Errors
    ///
    /// Returns an `Err(AgendaError)` if the contact data fails validation or the
    /// repository cannot store the contact.
    fn execute(&mut self) -> Result<Contact, AgendaError>;
}

impl<'a> CreateContact<'a> {
    /// Creates a new [`CreateContact`] use case from the given fields and repository.
    pub fn new(
        name: String,
        phone: String,
        email: String,
        agenda_repository: &'a mut dyn ContactRepositoryStore,
    ) -> Self {
        Self {
            contact: Contact::new(name, phone, email),
            agenda_repository,
        }
    }

    /// Validates that `name`, `phone_number`, and `email` are not blank.
    ///
    /// # Errors
    ///
    /// Returns the [`AgendaError`] for the first empty field found, or
    /// [`AgendaError::AlreadyExists`] if a contact with the same name exists.
    fn is_valid_request(&self) -> Result<(), AgendaError> {
        if self.contact.name.trim().is_empty() {
            return Err(AgendaError::NameIsEmpty);
        }
        if self.contact.phone_number.trim().is_empty() {
            return Err(AgendaError::PhoneIsEmpty);
        }
        if self.contact.email.trim().is_empty() {
            return Err(AgendaError::EmailIsEmpty);
        }
        if self
            .agenda_repository
            .exists(&|c| c.name.trim() == self.contact.name.trim())?
        {
            return Err(AgendaError::AlreadyExists);
        }
        Ok(())
    }
}

impl<'a> CreateContactUseCase for CreateContact<'a> {
    /// Runs validation and delegates contact creation to `agenda_repository`.
    ///
    /// # Errors
    ///
    /// Returns an `Err(AgendaError)` if [`Self::is_valid_request`] fails.
    fn execute(&mut self) -> Result<Contact, AgendaError> {
        match self.is_valid_request() {
            Ok(()) => {
                self.agenda_repository.save(&self.contact)?;
                Ok(self.contact.clone())
            }
            Err(err) => Err(err),
        }
    }
}
