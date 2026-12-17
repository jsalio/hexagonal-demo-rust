use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde_json::{Value, json};
use std::sync::{MutexGuard, PoisonError};

use super::{SharedAgenda, api_error::ApiError, api_json::ApiJson, dto::CreateContactBody};

use crate::infrastructure::repository::agenda::Agenda;
use crate::{
    application::use_cases::contact::{
        create::{CreateContact, CreateContactUseCase},
        edit::{EditContact, EditContactUseCase},
        list::{ListContacts, ListContactsUseCase},
        remove::{RemoveContact, RemoveContactUseCase},
        search::{SearchContacts, SearchContactsUseCase},
    },
    presentation::api::dto::ListParams,
};
use crate::{domain::contact::Contact, presentation::api::dto::EditContactBody};

/// Locks the agenda. If another request panicked while holding the lock (the mutex is
/// "poisoned"), we keep going instead of failing every later request: `Agenda` persists
/// before it commits in memory, so its state is still consistent.
fn lock(agenda: &SharedAgenda) -> MutexGuard<'_, Agenda> {
    agenda.lock().unwrap_or_else(PoisonError::into_inner)
}

pub async fn list_or_search(
    State(agenda): State<SharedAgenda>,
    Query(params): Query<ListParams>,
) -> Json<Vec<Contact>> {
    let agenda = lock(&agenda);
    let contacts = match params.q {
        Some(query) => SearchContacts::new(query, &*agenda).execute(),
        None => ListContacts::new(&*agenda).execute().to_vec(),
    };
    Json(contacts)
}

/// `POST /contacts` crea el contacto y lo devuelve con `201`.
pub async fn create(
    State(agenda): State<SharedAgenda>,
    ApiJson(body): ApiJson<CreateContactBody>,
) -> Result<(StatusCode, Json<Contact>), ApiError> {
    let mut agenda = lock(&agenda);
    let contact =
        CreateContact::new(body.name, body.phone_number, body.email, &mut *agenda).execute()?;
    Ok((StatusCode::CREATED, Json(contact)))
}

/// `PUT /contacts/{name}` reemplaza teléfono y email de un contacto existente.
pub async fn edit(
    State(agenda): State<SharedAgenda>,
    Path(name): Path<String>,
    ApiJson(body): ApiJson<EditContactBody>,
) -> Result<Json<Contact>, ApiError> {
    let mut agenda = lock(&agenda);
    let contact = EditContact::new(name, body.phone_number, body.email, &mut *agenda).execute()?;
    Ok(Json(contact))
}

/// `DELETE /contacts/{name}` elimina el contacto y responde `204`.
pub async fn remove(
    State(agenda): State<SharedAgenda>,
    Path(name): Path<String>,
) -> Result<StatusCode, ApiError> {
    let mut agenda = lock(&agenda);
    RemoveContact::new(name, &mut *agenda).execute()?;
    Ok(StatusCode::NO_CONTENT)
}

/// Fallback for paths that match no route: `404` with the API's JSON error shape.
pub async fn not_found() -> (StatusCode, Json<Value>) {
    (
        StatusCode::NOT_FOUND,
        Json(json!({ "error": "Route not found" })),
    )
}

/// Fallback for a known path used with an unsupported method: `405` as JSON.
pub async fn method_not_allowed() -> (StatusCode, Json<Value>) {
    (
        StatusCode::METHOD_NOT_ALLOWED,
        Json(json!({ "error": "Method not allowed" })),
    )
}
