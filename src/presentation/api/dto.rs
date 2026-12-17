//! Request and query shapes of the HTTP API.

use serde::Deserialize;

/// Body of `POST /contacts`.
#[derive(Deserialize)]
pub struct CreateContactBody {
    pub name: String,
    pub phone_number: String,
    pub email: String,
}

/// Body of `PUT /contacts/{name}`. The name comes from the path and cannot change.
#[derive(Deserialize)]
pub struct EditContactBody {
    pub phone_number: String,
    pub email: String,
}

/// Query string of `GET /contacts`.
#[derive(Deserialize)]
pub struct ListParams {
    /// When present, only contacts whose name contains it (case-insensitive) are returned.
    pub q: Option<String>,
}
