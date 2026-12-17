use axum::{
    Json,
    extract::{FromRequest, Request},
    http::StatusCode,
};
use serde_json::Value;

use super::dto::ErrorBody;

/// A request body that builds itself from raw JSON and runs its validation rules on the
/// way. Returning the reasons as text keeps this trait independent of any validation crate.
pub(super) trait Validated: Sized {
    fn parse(value: &Value) -> Result<Self, String>;
}

/// Drop-in replacement for [`axum::Json`] on the input side.
///
/// It reads the body as JSON, validates it through [`Validated`] and, when anything is
/// rejected (invalid JSON, a wrong `content-type`, a rule that fails), answers
/// `{"error": "<reason>"}` like the rest of the API instead of axum's plain-text message.
pub struct ApiJson<T>(pub T);

fn reject(status: StatusCode, error: String) -> (StatusCode, Json<ErrorBody>) {
    (status, Json(ErrorBody { error }))
}

impl<S, T> FromRequest<S> for ApiJson<T>
where
    S: Send + Sync,
    T: Validated,
{
    type Rejection = (StatusCode, Json<ErrorBody>);

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        // 400 for broken JSON and 415 for a wrong content-type come from `Json<Value>`.
        let Json(value) = Json::<Value>::from_request(request, state)
            .await
            .map_err(|rejection| reject(rejection.status(), rejection.body_text()))?;
        // The rules run on the raw value, so every failing field is reported at once.
        T::parse(&value)
            .map(ApiJson)
            .map_err(|reasons| reject(StatusCode::UNPROCESSABLE_ENTITY, reasons))
    }
}
