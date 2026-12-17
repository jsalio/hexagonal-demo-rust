mod api_error;
mod api_json;
mod dto;
mod handler;
mod openapi;
use std::io;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::routing::{get, put};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::infrastructure::repository::agenda::Agenda;
use crate::presentation::api::handler::{
    create, edit, list_or_search, method_not_allowed, not_found, remove,
};
use crate::presentation::api::openapi::ApiDoc;

type SharedAgenda = Arc<Mutex<Agenda>>;

/// Builds the router with every route and the shared agenda as state.
///
/// Kept apart from [`run`] so tests can drive the exact same routes without opening a port.
pub(crate) fn router(agenda: SharedAgenda) -> Router {
    Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/contacts", get(list_or_search).post(create))
        .route("/contacts/{name}", put(edit).delete(remove))
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .fallback(not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .with_state(agenda)
}

/// Serves the API on `localhost:3000` until the process stops.
///
/// Takes the agenda by value: every request runs on a pool thread that can outlive
/// any borrow, so the server must own it, shared behind `Arc<Mutex<_>>`.
pub fn run(agenda: Agenda) -> io::Result<()> {
    let app = router(Arc::new(Mutex::new(agenda)));

    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on(async {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
        println!("Server running on http://localhost:3000");
        axum::serve(listener, app).await
    })
}
