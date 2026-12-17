//! Request and response shapes of the HTTP API.
//!
//! They live here, apart from the domain, so the JSON the API publishes does not depend
//! on how `Contact` is laid out and the domain does not need to know about OpenAPI.

use super::api_json::Validated;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt::Display;
use utoipa::{IntoParams, ToSchema};
use zod_rs::prelude::*;

use crate::domain::contact::Contact;

/// Body of `POST /contacts`.
#[derive(Deserialize, ToSchema, ZodSchema)]
pub struct CreateContactBody {
    /// Name that identifies the contact. Must not be blank.
    #[schema(example = "Ana")]
    #[zod(regex(r"\S"))]
    pub name: String,
    /// Phone number. Must not be blank.
    #[schema(example = "809-555-0100")]
    #[zod(regex(r"\S"))]
    pub phone_number: String,
    /// Email address. Must not be blank.
    #[schema(example = "ana@mail.com")]
    #[zod(regex(r"\S"))]
    pub email: String,
}

/// Body of `PUT /contacts/{name}`. The name comes from the path and cannot change.
#[derive(Deserialize, ToSchema, ZodSchema)]
pub struct EditContactBody {
    /// New phone number. Must not be blank.
    #[schema(example = "809-555-0199")]
    #[zod(regex(r"\S"))]
    pub phone_number: String,
    /// New email address. Must not be blank.
    #[schema(example = "ana.nueva@mail.com")]
    #[zod(regex(r"\S"))]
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

impl Validated for CreateContactBody {
    fn parse(value: &Value) -> Result<Self, String> {
        Self::validate_and_parse(value).map_err(|result| join_reasons(result.issues))
    }
}

impl Validated for EditContactBody {
    fn parse(value: &Value) -> Result<Self, String> {
        Self::validate_and_parse(value).map_err(|result| join_reasons(result.issues))
    }
}

/// Joins every failed rule into one message: `name: ...; email: ...`.
fn join_reasons<I: Display>(issues: impl IntoIterator<Item = I>) -> String {
    issues
        .into_iter()
        .map(|issue| issue.to_string())
        .collect::<Vec<_>>()
        .join("; ")
}
