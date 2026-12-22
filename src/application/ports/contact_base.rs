use crate::application::ports::repository_base::RepositoryBase;
use crate::domain::contact::Contact;
use crate::domain::error::AgendaError;

pub trait ContactRepositoryStore: RepositoryBase<Contact, Error = AgendaError> {}

impl<T> ContactRepositoryStore for T where T: RepositoryBase<Contact, Error = AgendaError> {}
