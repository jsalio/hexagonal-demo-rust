use axum::{Json, http::StatusCode, response::IntoResponse};

use super::dto::ErrorBody;
use crate::domain::error::AgendaError;

const INTERNAL_ERROR_MESSAGE: &str = "Internal server error";

pub struct ApiError(pub AgendaError);

impl From<AgendaError> for ApiError {
    fn from(error: AgendaError) -> Self {
        ApiError(error)
    }
}

impl IntoResponse for ApiError {
    /// Answers `{"error": "<message>"}` with the status that matches the error.
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self.0 {
            // Storage details (paths, SQL errors) must not reach the client, but they
            // are logged on the server so a 500 can still be diagnosed.
            AgendaError::Storage(ref error) => {
                eprintln!("storage error: {error:?}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    INTERNAL_ERROR_MESSAGE.to_string(),
                )
            }
            AgendaError::AlreadyExists => (StatusCode::CONFLICT, self.0.to_string()),
            AgendaError::NotFound => (StatusCode::NOT_FOUND, self.0.to_string()),
            AgendaError::EmailIsEmpty
            | AgendaError::NameIsEmpty
            | AgendaError::PhoneIsEmpty
            | AgendaError::IncorrectData => (StatusCode::UNPROCESSABLE_ENTITY, self.0.to_string()),
        };
        (status, Json(ErrorBody { error: message })).into_response()
    }
}
