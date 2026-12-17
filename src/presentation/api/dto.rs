//! Request and response shapes of the HTTP API.
//!
//! They live here, apart from the domain, so the JSON the API publishes does not depend
//! on how `Contact` is laid out and the domain does not need to know about OpenAPI.

use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::domain::contact::Contact;

/// Body of `POST /contacts`.
#[derive(Deserialize, ToSchema)]
pub struct CreateContactBody {
    /// Name that identifies the contact. Must not be blank.
    #[schema(example = "Ana")]
    pub name: String,
    /// Phone number. Must not be blank.
    #[schema(example = "809-555-0100")]
    pub phone_number: String,
    /// Email address. Must not be blank.
    #[schema(example = "ana@mail.com")]
    pub email: String,
}

/// Body of `PUT /contacts/{name}`. The name comes from the path and cannot change.
#[derive(Deserialize, ToSchema)]
pub struct EditContactBody {
    /// New phone number. Must not be blank.
    #[schema(example = "809-555-0199")]
    pub phone_number: String,
    /// New email address. Must not be blank.
    #[schema(example = "ana.nueva@mail.com")]
    pub email: String,
}

/// Query string of `GET /contacts`.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListParams {
    /// When present, only contacts whose name contains it (case-insensitive) are returned.
    pub q: Option<String>,
}

/// A contact as the API returns it.
#[derive(Serialize, ToSchema)]
pub struct ContactResponse {
    #[schema(example = "Ana")]
    pub name: String,
    #[schema(example = "809-555-0100")]
    pub phone_number: String,
    #[schema(example = "ana@mail.com")]
    pub email: String,
}

impl From<Contact> for ContactResponse {
    fn from(contact: Contact) -> Self {
        ContactResponse {
            name: contact.name,
            phone_number: contact.phone_number,
            email: contact.email,
        }
    }
}

/// Body of every error response.
#[derive(Serialize, ToSchema)]
pub struct ErrorBody {
    /// Human-readable reason. For `500` it is always generic: details stay in the server log.
    #[schema(example = "Contact not found")]
    pub error: String,
}
