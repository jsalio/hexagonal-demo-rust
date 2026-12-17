use axum::{
    Json,
    extract::{FromRequest, Request},
    http::StatusCode,
};
use serde::de::DeserializeOwned;

use super::dto::ErrorBody;

/// Drop-in replacement for [`axum::Json`] on the input side.
///
/// It parses the body exactly like `Json<T>`, but when the body is rejected (invalid JSON,
/// a missing field, a wrong `content-type`) it answers `{"error": "<reason>"}` like the
/// rest of the API instead of axum's plain-text message.
pub struct ApiJson<T>(pub T);

impl<S, T> FromRequest<S> for ApiJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = (StatusCode, Json<ErrorBody>);

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        match Json::<T>::from_request(request, state).await {
            Ok(Json(value)) => Ok(ApiJson(value)),
            Err(rejection) => Err((
                rejection.status(),
                Json(ErrorBody {
                    error: rejection.body_text(),
                }),
            )),
        }
    }
}
