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
}

impl From<StorageError> for AgendaError {
    fn from(error: StorageError) -> Self {
        AgendaError::Storage(error)
    }
}

impl std::fmt::Display for AgendaError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            AgendaError::NotFound => write!(f, "Contacto no encontrado"),
            AgendaError::IncorrectData => write!(f, "No se puede editar el nombre"),
            AgendaError::AlreadyExists => write!(f, "El contacto ya existe"),
            AgendaError::Storage(StorageError::NotFound) => write!(f, "Archivo no encontrado"),
            AgendaError::Storage(StorageError::Io(msg)) => {
                write!(f, "No se pudo acceder al almacenamiento: {msg}")
            }
            AgendaError::Storage(StorageError::FormatError(msg)) => {
                write!(f, "Datos inválidos: {msg}")
            }
        }
    }
}
