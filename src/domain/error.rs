#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageError {
    NotFound,
    Io(String),
    FormatError(String),
}

#[derive(Debug, PartialEq, Eq)]
pub enum AgendaError {
    NotFound,
    IncorrectData,
    AlreadyExists,
    Storage(StorageError),
    PhoneIsEmpty,
    EmailIsEmpty,
    NameIsEmpty,
}

impl From<StorageError> for AgendaError {
    fn from(error: StorageError) -> Self {
        AgendaError::Storage(error)
    }
}

impl std::fmt::Display for AgendaError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            AgendaError::NotFound => write!(f, "Contact not found"),
            AgendaError::IncorrectData => write!(f, "Cannot edit the contact name"),
            AgendaError::AlreadyExists => write!(f, "Contact already exists"),
            AgendaError::PhoneIsEmpty => write!(f, "Phone is empty"),
            AgendaError::EmailIsEmpty => write!(f, "Email is empty"),
            AgendaError::NameIsEmpty => write!(f, "Name is empty"),
            AgendaError::Storage(StorageError::NotFound) => write!(f, "File not found"),
            AgendaError::Storage(StorageError::Io(msg)) => {
                write!(f, "Could not access storage: {msg}")
            }
            AgendaError::Storage(StorageError::FormatError(msg)) => {
                write!(f, "Invalid data: {msg}")
            }
        }
    }
}
