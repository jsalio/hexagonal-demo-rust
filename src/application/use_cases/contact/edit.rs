use crate::{
    application::ports::contact_base::ContactRepositoryStore,
    domain::{contact::Contact, error::AgendaError},
};

/// Use case that validates and applies an edit to an existing [`Contact`] in a
/// [`ContactRepositoryStore`].
///
/// The contact is identified by its name, which cannot be changed. Holds an
/// exclusive borrow of the repository for as long as the use case lives.
pub struct EditContact<'a> {
    /// Contact with the new data; its name identifies the contact to edit.
    contact: Contact,
    /// Mutable reference to the repository where the contact is updated.
    agenda_repository: &'a mut dyn ContactRepositoryStore,
}

/// Execution contract for the edit-contact use case.
pub trait EditContactUseCase {
    /// Validates the new data, updates the contact in the repository, and returns the
    /// updated [`Contact`].
    ///
    /// # Errors
    ///
    /// Returns an `Err(AgendaError)` if a field is empty, the contact does not exist
    /// ([`AgendaError::NotFound`]), or the repository cannot store the change.
    fn execute(&mut self) -> Result<Contact, AgendaError>;
}

impl<'a> EditContact<'a> {
    /// Creates a new [`EditContact`] use case.
    ///
    /// `name` identifies the contact to edit; `phone` and `email` are its new values.
    pub fn new(
        name: String,
        phone: String,
        email: String,
        agenda_repository: &'a mut dyn ContactRepositoryStore,
    ) -> Self {
        EditContact {
            contact: Contact::new(name, phone, email),
            agenda_repository,
        }
    }

    /// Checks that no field is blank and that the contact exists.
    ///
    /// # Errors
    ///
    /// Returns the [`AgendaError`] for the first blank field found (name, phone, email),
    /// or [`AgendaError::NotFound`] if no contact has that name.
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
        if !self
            .agenda_repository
            .exists(&|c| c.name.trim() == self.contact.name.trim())?
        {
            return Err(AgendaError::NotFound);
        }
        Ok(())
    }
}

impl EditContactUseCase for EditContact<'_> {
    fn execute(&mut self) -> Result<Contact, AgendaError> {
        match self.is_valid_request() {
            Ok(()) => {
                self.agenda_repository.update(&self.contact)?;
                Ok(self.contact.clone())
            }
            Err(err) => Err(err),
        }
    }
}
