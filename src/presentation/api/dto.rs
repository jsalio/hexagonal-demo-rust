//! Request and response shapes of the HTTP API.
//!
//! They live here, apart from the domain, so the JSON the API publishes does not depend
//! on how `Contact` is laid out and the domain does not need to know about OpenAPI.

use super::api_json::Validated;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::{IntoParams, ToSchema};
use zod_rs::prelude::*;
use zod_rs_util::{ValidationError, ValidationIssue};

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

/// The pattern behind `#[zod(regex(r"\S"))]`. Every body field uses it to mean "not blank",
/// and `#[zod(...)]` only accepts a literal, so keep this in step with those attributes.
const NOT_BLANK_PATTERN: &str = r"\S";

/// One failed rule as `field: reason`. The "not blank" rule is a regex, so zod would report
/// `must match pattern \S`; that is translated, everything else keeps zod's own text.
fn reason(issue: &ValidationIssue) -> String {
    let message = match &issue.error {
        ValidationError::InvalidFormat {
            detail: Some(pattern),
            ..
        } if pattern == NOT_BLANK_PATTERN => "must not be blank".to_string(),
        other => other.to_string(),
    };
    if issue.path.is_empty() {
        message
    } else {
        format!("{}: {message}", issue.path.join("."))
    }
}

/// Joins every failed rule into one message: `name: ...; email: ...`.
fn join_reasons(issues: Vec<ValidationIssue>) -> String {
    issues.iter().map(reason).collect::<Vec<_>>().join("; ")
}
