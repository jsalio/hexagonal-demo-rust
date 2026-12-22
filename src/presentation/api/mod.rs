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

use crate::application::ports::contact_base::ContactRepositoryStore;
use crate::presentation::api::handler::{
    create, edit, list_or_search, method_not_allowed, not_found, remove,
};
use crate::presentation::api::openapi::ApiDoc;

/// The contact store shared by every request. It is a trait object so the handlers do not
/// depend on any storage, and it is `Send` so tokio can move it between worker threads.
type SharedStore = Arc<Mutex<Box<dyn ContactRepositoryStore + Send>>>;

/// Builds the router with every route and the shared store as state.
///
/// Kept apart from [`run`] so tests can drive the exact same routes without opening a port.
pub(crate) fn router(store: SharedStore) -> Router {
    Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/contacts", get(list_or_search).post(create))
        .route("/contacts/{name}", put(edit).delete(remove))
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .fallback(not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .with_state(store)
}

/// Port used when `API_PORT` is not set.
const DEFAULT_PORT: u16 = 3000;

/// Resolves the port from the value of `API_PORT`: unset or blank means [`DEFAULT_PORT`];
/// anything else must be a number between 1 and 65535. A bad value is an error, not a
/// silent fallback, so a typo in `.env` does not quietly start the server elsewhere.
pub(crate) fn port_from(value: Option<&str>) -> io::Result<u16> {
    match value.map(str::trim) {
        None | Some("") => Ok(DEFAULT_PORT),
        Some(text) => match text.parse::<u16>() {
            Ok(port) if port != 0 => Ok(port),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("API_PORT must be a number between 1 and 65535, got {text:?}"),
            )),
        },
    }
}

/// Serves the API on `127.0.0.1` at the port from `API_PORT` (3000 by default) until the
/// process stops.
///
/// Takes the store by value: every request runs on a pool thread that can outlive
/// any borrow, so the server must own it, shared behind `Arc<Mutex<_>>`.
pub fn run(store: Box<dyn ContactRepositoryStore + Send>) -> io::Result<()> {
    let port = port_from(std::env::var("API_PORT").ok().as_deref())?;
    let app = router(Arc::new(Mutex::new(store)));

    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on(async {
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
        println!("Server running on http://localhost:{port}");
        axum::serve(listener, app).await
    })
}
