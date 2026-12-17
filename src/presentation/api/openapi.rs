use utoipa::OpenApi;

use super::dto::{ContactResponse, CreateContactBody, EditContactBody, ErrorBody};
use super::handler;

/// The OpenAPI document of the API, assembled at compile time from the
/// `#[utoipa::path]` annotations on the handlers and the `ToSchema` types.
///
/// Every new handler must be listed in `paths(...)`, and every type that appears only
/// inside another (not as a direct request/response body) in `components(...)`.
#[derive(OpenApi)]
#[openapi(
    info(
        title = "mini_agend API",
        description = "Contact book over HTTP. Every error answers `{\"error\": \"<message>\"}`."
    ),
    paths(
        handler::list_or_search,
        handler::create,
        handler::edit,
        handler::remove
    ),
    components(schemas(ContactResponse, CreateContactBody, EditContactBody, ErrorBody)),
    tags((name = "contacts", description = "Create, read, update and delete contacts"))
)]
pub struct ApiDoc;
