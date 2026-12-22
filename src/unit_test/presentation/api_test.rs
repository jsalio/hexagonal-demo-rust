use std::sync::{Arc, Mutex};

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

use crate::presentation::api::{port_from, router};
use crate::unit_test::helpers::stub_storage::StubStorage;
use crate::{
    application::ports::contact_base::ContactRepositoryStore, domain::error::StorageError,
};

/// A router wired exactly like the real one, but backed by an in-memory store.
fn app() -> Router {
    app_with(StubStorage::default())
}

/// Same router, backed by the given store (e.g. one that fails on write).
fn app_with(storage: impl ContactRepositoryStore + Send + 'static) -> Router {
    router(Arc::new(Mutex::new(Box::new(storage))))
}

/// Sends one request through the router (no socket involved) and returns the status
/// plus the raw body text. `body` is a JSON value sent with `content-type: application/json`.
async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, String) {
    let body = body.map(|json| ("application/json", json.to_string()));
    send_raw(app, method, uri, body).await
}

/// Like [`send`], but the body is arbitrary text with an explicit `content-type`,
/// so tests can send malformed JSON or the wrong media type.
async fn send_raw(
    app: &Router,
    method: Method,
    uri: &str,
    body: Option<(&str, String)>,
) -> (StatusCode, String) {
    let mut builder = Request::builder().method(method).uri(uri);
    let body = match body {
        Some((content_type, text)) => {
            builder = builder.header("content-type", content_type);
            Body::from(text)
        }
        None => Body::empty(),
    };
    // `oneshot` consumes the service, so each request works on its own clone of the router.
    // Clones share the same state, because the state is an `Arc`.
    let response = app
        .clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

fn as_json(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

fn jorge() -> Value {
    json!({ "name": "Jorge", "phone_number": "111", "email": "jorge@mail.com" })
}

#[tokio::test]
async fn post_creates_the_contact_and_get_lists_it() {
    let app = app();

    let (status, body) = send(&app, Method::POST, "/contacts", Some(jorge())).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(as_json(&body), jorge());

    let (status, body) = send(&app, Method::GET, "/contacts", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(as_json(&body), json!([jorge()]));
}

#[tokio::test]
async fn post_a_duplicate_returns_409() {
    let app = app();
    send(&app, Method::POST, "/contacts", Some(jorge())).await;

    let (status, body) = send(&app, Method::POST, "/contacts", Some(jorge())).await;

    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(as_json(&body), json!({ "error": "Contact already exists" }));
}
#[tokio::test]
async fn post_with_a_blank_field_returns_422_and_stores_nothing() {
    let app = app();
    let blank = json!({ "name": "   ", "phone_number": "111", "email": "a@b.c" });

    let (status, body) = send(&app, Method::POST, "/contacts", Some(blank)).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        as_json(&body),
        json!({ "error": "name: must not be blank" })
    );
    let (_, list) = send(&app, Method::GET, "/contacts", None).await;
    assert_eq!(as_json(&list), json!([]));
}

#[tokio::test]
async fn post_reports_every_blank_field_at_once() {
    let app = app();
    let blank = json!({ "name": "", "phone_number": " ", "email": "\t" });

    let (status, body) = send(&app, Method::POST, "/contacts", Some(blank)).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let error = as_json(&body)["error"].as_str().unwrap().to_string();
    for field in ["name", "phone_number", "email"] {
        let expected = format!("{field}: must not be blank");
        assert!(
            error.contains(&expected),
            "{expected:?} missing in: {error}"
        );
    }
}

#[tokio::test]
async fn put_with_a_blank_field_returns_422() {
    let app = app();
    send(&app, Method::POST, "/contacts", Some(jorge())).await;
    let blank = json!({ "phone_number": "  ", "email": "new@mail.com" });

    let (status, body) = send(&app, Method::PUT, "/contacts/Jorge", Some(blank)).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        as_json(&body),
        json!({ "error": "phone_number: must not be blank" })
    );
}

#[tokio::test]
async fn post_with_a_missing_field_is_rejected_before_reaching_the_use_case() {
    let app = app();

    let (status, body) = send(
        &app,
        Method::POST,
        "/contacts",
        Some(json!({ "name": "x" })),
    )
    .await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let error = as_json(&body)["error"].as_str().unwrap().to_string();
    assert!(
        error.contains("phone_number"),
        "unexpected message: {error}"
    );
    let (_, list) = send(&app, Method::GET, "/contacts", None).await;
    assert_eq!(as_json(&list), json!([]));
}

#[tokio::test]
async fn post_with_malformed_json_returns_400_as_json() {
    let app = app();
    let broken = Some(("application/json", "{ \"name\": ".to_string()));

    let (status, body) = send_raw(&app, Method::POST, "/contacts", broken).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(as_json(&body)["error"].is_string());
}

#[tokio::test]
async fn post_without_the_json_content_type_returns_415_as_json() {
    let app = app();
    let plain = Some(("text/plain", jorge().to_string()));

    let (status, body) = send_raw(&app, Method::POST, "/contacts", plain).await;

    assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert!(as_json(&body)["error"].is_string());
}

#[tokio::test]
async fn put_updates_phone_and_email() {
    let app = app();
    send(&app, Method::POST, "/contacts", Some(jorge())).await;
    let update = json!({ "phone_number": "222", "email": "new@mail.com" });

    let (status, body) = send(&app, Method::PUT, "/contacts/Jorge", Some(update)).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        as_json(&body),
        json!({ "name": "Jorge", "phone_number": "222", "email": "new@mail.com" })
    );
    let (_, list) = send(&app, Method::GET, "/contacts", None).await;
    assert_eq!(as_json(&list)[0]["phone_number"], "222");
}

#[tokio::test]
async fn put_an_unknown_contact_returns_404() {
    let app = app();
    let update = json!({ "phone_number": "222", "email": "new@mail.com" });

    let (status, body) = send(&app, Method::PUT, "/contacts/Nadie", Some(update)).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(as_json(&body), json!({ "error": "Contact not found" }));
}

#[tokio::test]
async fn delete_removes_the_contact_and_a_second_delete_returns_404() {
    let app = app();
    send(&app, Method::POST, "/contacts", Some(jorge())).await;

    let (first, _) = send(&app, Method::DELETE, "/contacts/Jorge", None).await;
    let (second, _) = send(&app, Method::DELETE, "/contacts/Jorge", None).await;

    assert_eq!(first, StatusCode::NO_CONTENT);
    assert_eq!(second, StatusCode::NOT_FOUND);
    let (_, list) = send(&app, Method::GET, "/contacts", None).await;
    assert_eq!(as_json(&list), json!([]));
}

#[tokio::test]
async fn get_with_q_searches_by_name_ignoring_case() {
    let app = app();
    send(&app, Method::POST, "/contacts", Some(jorge())).await;
    let ana = json!({ "name": "Ana", "phone_number": "333", "email": "ana@mail.com" });
    send(&app, Method::POST, "/contacts", Some(ana)).await;

    let (status, body) = send(&app, Method::GET, "/contacts?q=JOR", None).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(as_json(&body), json!([jorge()]));
}

#[tokio::test]
async fn a_storage_failure_returns_500_without_leaking_its_details() {
    let failing = StubStorage {
        write_error: Some(StorageError::Io(
            "disk full at /secret/path/agenda.db".into(),
        )),
        ..Default::default()
    };
    let app = app_with(failing);

    let (status, body) = send(&app, Method::POST, "/contacts", Some(jorge())).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(as_json(&body), json!({ "error": "Internal server error" }));
    assert!(!body.contains("disk full") && !body.contains("/secret/path"));
    // The failed write must not leave the contact behind in the store.
    let (_, list) = send(&app, Method::GET, "/contacts", None).await;
    assert_eq!(as_json(&list), json!([]));
}

#[tokio::test]
async fn a_read_failure_on_list_and_search_returns_500_without_leaking_its_details() {
    for uri in ["/contacts", "/contacts?q=ana"] {
        let failing = StubStorage {
            read_error: Some(StorageError::FormatError(
                "corrupt data at /secret/path/agenda.db".into(),
            )),
            ..Default::default()
        };
        let app = app_with(failing);

        let (status, body) = send(&app, Method::GET, uri, None).await;

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "GET {uri}");
        assert_eq!(as_json(&body), json!({ "error": "Internal server error" }));
        assert!(!body.contains("corrupt") && !body.contains("/secret/path"));
    }
}

#[tokio::test]
async fn an_unknown_route_returns_404_as_json() {
    let app = app();

    let (status, body) = send(&app, Method::GET, "/nope", None).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(as_json(&body), json!({ "error": "Route not found" }));
}

#[tokio::test]
async fn an_unsupported_method_returns_405_as_json() {
    let app = app();

    let (status, body) = send(&app, Method::PATCH, "/contacts", None).await;

    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(as_json(&body), json!({ "error": "Method not allowed" }));
}

#[tokio::test]
async fn the_openapi_document_describes_every_endpoint() {
    let app = app();

    let (status, body) = send(&app, Method::GET, "/api-docs/openapi.json", None).await;

    assert_eq!(status, StatusCode::OK);
    let doc = as_json(&body);
    // (path, method, status codes the handler can answer)
    let expected = [
        ("/contacts", "get", vec!["200", "500"]),
        (
            "/contacts",
            "post",
            vec!["201", "400", "409", "415", "422", "500"],
        ),
        (
            "/contacts/{name}",
            "put",
            vec!["200", "400", "404", "415", "422", "500"],
        ),
        ("/contacts/{name}", "delete", vec!["204", "404", "500"]),
    ];
    for (path, method, codes) in expected {
        let operation = &doc["paths"][path][method];
        assert!(!operation.is_null(), "{method} {path} is not documented");
        for code in codes {
            assert!(
                !operation["responses"][code].is_null(),
                "{method} {path} does not document {code}"
            );
        }
    }
    let params = doc["paths"]["/contacts"]["get"]["parameters"].to_string();
    assert!(params.contains("\"q\"") && params.contains("query"));
}

#[tokio::test]
async fn swagger_ui_is_served() {
    let app = app();

    let (status, body) = send(&app, Method::GET, "/swagger-ui/", None).await;

    assert_eq!(status, StatusCode::OK);
    assert!(body.to_lowercase().contains("swagger"));
}

#[test]
fn the_port_defaults_to_3000_when_unset_or_blank() {
    assert_eq!(port_from(None).unwrap(), 3000);
    assert_eq!(port_from(Some("")).unwrap(), 3000);
    assert_eq!(port_from(Some("   ")).unwrap(), 3000);
}

#[test]
fn the_port_is_read_from_the_value() {
    assert_eq!(port_from(Some("8080")).unwrap(), 8080);
    assert_eq!(port_from(Some(" 8080 ")).unwrap(), 8080);
    assert_eq!(port_from(Some("65535")).unwrap(), 65535);
}

#[test]
fn an_invalid_port_is_an_error_that_names_the_variable() {
    for bad in ["abc", "0", "-1", "65536", "80.5"] {
        let error = port_from(Some(bad)).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput, "{bad}");
        assert!(error.to_string().contains("API_PORT"), "{bad}");
    }
}
