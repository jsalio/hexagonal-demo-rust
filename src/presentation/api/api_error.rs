use axum::{http::StatusCode, response::IntoResponse};

use crate::domain::error::AgendaError;
const INTERNAL_ERROR_MESSAGE: &str = "Internal server error";
pub struct ApiError(pub AgendaError);

impl From<AgendaError> for ApiError {
    fn from(error: AgendaError) -> Self {
        ApiError(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        match self.0 {
            AgendaError::Storage(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, INTERNAL_ERROR_MESSAGE).into_response()
            }
            AgendaError::AlreadyExists => {
                (StatusCode::CONFLICT, self.0.to_string()).into_response()
            }
            AgendaError::EmailIsEmpty | AgendaError::NameIsEmpty | AgendaError::PhoneIsEmpty => {
                (StatusCode::UNPROCESSABLE_ENTITY, self.0.to_string()).into_response()
            }
            AgendaError::NotFound => (StatusCode::NOT_FOUND, self.0.to_string()).into_response(),
            AgendaError::IncorrectData => {
                (StatusCode::UNPROCESSABLE_ENTITY, self.0.to_string()).into_response()
            }
        }
    }
}
