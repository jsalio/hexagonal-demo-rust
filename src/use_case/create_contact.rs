//! Use case for creating and storing a new contact.

use crate::contact::Contact;
use crate::contract::contact_repository::AgendaRespository;

/// Use case that validates and registers a new [`Contact`] in an [`AgendaRespository`].
pub struct CreateContact<'a> {
    /// Contact constructed from the input data.
    contact: Contact,
    /// Mutable reference to the repository where the contact will be stored.
    agenda_repository: &'a mut dyn AgendaRespository,
}

/// Execution contract for the create-contact use case.
pub trait CreateContactUseCase {
    /// Validates the contact data, adds it to the repository, and returns the created [`Contact`].
    ///
    /// # Errors
    ///
    /// Returns an `Err(String)` if the contact data fails validation.
    fn execute(&mut self) -> Result<Contact, String>;
}

impl<'a> CreateContact<'a> {
    /// Creates a new [`CreateContact`] use case from the given fields and repository.
    pub fn new(
        name: String,
        phone: String,
        email: String,
        agenda_repository: &'a mut dyn AgendaRespository,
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
    /// Returns an `Err(String)` describing the first empty field found.
    fn is_valid_request(&self) -> Result<(), String> {
        if self.contact.name.trim().is_empty() {
            return Err("Name is empty".to_string());
        }
        if self.contact.phone_number.trim().is_empty() {
            return Err("Phone is empty".to_string());
        }
        if self.contact.email.trim().is_empty() {
            return Err("Email is empty".to_string());
        }
        if (self.agenda_repository.get_contact(&self.contact.name)).is_some() {
            return Err("Contact already exists".to_string());
        }
        Ok(())
    }
}

impl<'a> CreateContactUseCase for CreateContact<'a> {
    /// Runs validation and delegates contact creation to `agenda_repository`.
    ///
    /// # Errors
    ///
    /// Returns an `Err(String)` if [`Self::is_valid_request`] fails.
    fn execute(&mut self) -> Result<Contact, String> {
        match self.is_valid_request() {
            Ok(()) => {
                self.agenda_repository
                    .add_contact(self.contact.clone())
                    .map_err(|err| err.to_string())?;
                Ok(self.contact.clone())
            }
            Err(err) => Err(err),
        }
    }
}
