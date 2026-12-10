#[derive(Debug, PartialEq, Eq)]
pub enum AgendaError {
    NotFound,
    IncorrectData,
    AlreadyExists,
}

impl std::fmt::Display for AgendaError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            AgendaError::NotFound => write!(f, "Contacto no encontrado"),
            AgendaError::IncorrectData => write!(f, "No se puede editar el nombre"),
            AgendaError::AlreadyExists => write!(f, "El contacto ya existe"),
        }
    }
}
