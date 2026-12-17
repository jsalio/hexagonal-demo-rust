use std::sync::{MutexGuard, PoisonError};

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};

use super::{
    SharedAgenda,
    api_error::ApiError,
    api_json::ApiJson,
    dto::{ContactResponse, CreateContactBody, EditContactBody, ErrorBody, ListParams},
};
use crate::application::use_cases::contact::{
    create::{CreateContact, CreateContactUseCase},
    edit::{EditContact, EditContactUseCase},
    list::{ListContacts, ListContactsUseCase},
    remove::{RemoveContact, RemoveContactUseCase},
    search::{SearchContacts, SearchContactsUseCase},
};
use crate::infrastructure::repository::agenda::Agenda;

/// Locks the agenda. If another request panicked while holding the lock (the mutex is
/// "poisoned"), we keep going instead of failing every later request: `Agenda` persists
/// before it commits in memory, so its state is still consistent.
fn lock(agenda: &SharedAgenda) -> MutexGuard<'_, Agenda> {
    agenda.lock().unwrap_or_else(PoisonError::into_inner)
}

/// List or search contacts
///
/// Without `q` it returns every contact; with `q` only those whose name contains it.
#[utoipa::path(
    get,
    path = "/contacts",
    tag = "contacts",
    params(ListParams),
    responses(
        (status = 200, description = "The matching contacts, in insertion order", body = Vec<ContactResponse>),
    )
)]
pub async fn list_or_search(
    State(agenda): State<SharedAgenda>,
    Query(params): Query<ListParams>,
) -> Json<Vec<ContactResponse>> {
    let agenda = lock(&agenda);
    let contacts = match params.q {
        Some(query) => SearchContacts::new(query, &*agenda).execute(),
        None => ListContacts::new(&*agenda).execute().to_vec(),
    };
    Json(contacts.into_iter().map(ContactResponse::from).collect())
}

/// Create a contact
#[utoipa::path(
    post,
    path = "/contacts",
    tag = "contacts",
    request_body = CreateContactBody,
    responses(
        (status = 201, description = "The contact was created", body = ContactResponse),
        (status = 400, description = "The body is not valid JSON", body = ErrorBody),
        (status = 409, description = "A contact with that name already exists", body = ErrorBody),
        (status = 415, description = "The content-type is not application/json", body = ErrorBody),
        (status = 422, description = "A field is blank or missing", body = ErrorBody),
        (status = 500, description = "The storage failed; details stay in the server log", body = ErrorBody),
    )
)]
pub async fn create(
    State(agenda): State<SharedAgenda>,
    ApiJson(body): ApiJson<CreateContactBody>,
) -> Result<(StatusCode, Json<ContactResponse>), ApiError> {
    let mut agenda = lock(&agenda);
    let contact =
        CreateContact::new(body.name, body.phone_number, body.email, &mut *agenda).execute()?;
    Ok((StatusCode::CREATED, Json(contact.into())))
}

/// Replace a contact's phone and email
///
/// The name identifies the contact and cannot be changed.
#[utoipa::path(
    put,
    path = "/contacts/{name}",
    tag = "contacts",
    params(("name" = String, Path, description = "Name of the contact to edit", example = "Ana")),
    request_body = EditContactBody,
    responses(
        (status = 200, description = "The updated contact", body = ContactResponse),
        (status = 400, description = "The body is not valid JSON", body = ErrorBody),
        (status = 404, description = "There is no contact with that name", body = ErrorBody),
        (status = 415, description = "The content-type is not application/json", body = ErrorBody),
        (status = 422, description = "A field is blank or missing", body = ErrorBody),
        (status = 500, description = "The storage failed; details stay in the server log", body = ErrorBody),
    )
)]
pub async fn edit(
    State(agenda): State<SharedAgenda>,
    Path(name): Path<String>,
    ApiJson(body): ApiJson<EditContactBody>,
) -> Result<Json<ContactResponse>, ApiError> {
    let mut agenda = lock(&agenda);
    let contact = EditContact::new(name, body.phone_number, body.email, &mut *agenda).execute()?;
    Ok(Json(contact.into()))
}

/// Delete a contact
#[utoipa::path(
    delete,
    path = "/contacts/{name}",
    tag = "contacts",
    params(("name" = String, Path, description = "Name of the contact to delete", example = "Ana")),
    responses(
        (status = 204, description = "The contact was deleted"),
        (status = 404, description = "There is no contact with that name", body = ErrorBody),
        (status = 500, description = "The storage failed; details stay in the server log", body = ErrorBody),
    )
)]
pub async fn remove(
    State(agenda): State<SharedAgenda>,
    Path(name): Path<String>,
) -> Result<StatusCode, ApiError> {
    let mut agenda = lock(&agenda);
    RemoveContact::new(name, &mut *agenda).execute()?;
    Ok(StatusCode::NO_CONTENT)
}

/// Fallback for paths that match no route: `404` with the API's JSON error shape.
pub async fn not_found() -> (StatusCode, Json<ErrorBody>) {
    (
        StatusCode::NOT_FOUND,
        Json(ErrorBody {
            error: "Route not found".to_string(),
        }),
    )
}

/// Fallback for a known path used with an unsupported method: `405` as JSON.
pub async fn method_not_allowed() -> (StatusCode, Json<ErrorBody>) {
    (
        StatusCode::METHOD_NOT_ALLOWED,
        Json(ErrorBody {
            error: "Method not allowed".to_string(),
        }),
    )
}
