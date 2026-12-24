//! HTTP-level tests for the API router.
//!
//! Each test sends a real `http::Request` through the same router the Worker serves and
//! checks status, headers and the typed body. No network, no runtime: `tower::ServiceExt::
//! oneshot` drives the router in-process, so these run in milliseconds under `cargo test`.

use api::{ApiConfig, router};
use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode, header},
    response::Response,
};
use proptest::prelude::*;
use serde::de::DeserializeOwned;
use shared::{
    Item,
    api::{HealthResponse, ItemSummary, MAX_BODY_BYTES, MAX_ITEMS, Problem, SummaryRequest},
};
use tower::ServiceExt;

// --- helpers ---------------------------------------------------------------------------

async fn send(method: Method, uri: &str, body: Option<String>) -> Response {
    let mut request = Request::builder().method(method).uri(uri);
    if body.is_some() {
        request = request.header(header::CONTENT_TYPE, "application/json");
    }
    let request = request
        .body(body.map_or_else(Body::empty, Body::from))
        .expect("request builds");
    router(ApiConfig {
        environment: "test".into(),
        mode: "preview".into(),
    })
    .oneshot(request)
    .await
    .expect("router is infallible")
}

async fn json<T: DeserializeOwned>(response: Response) -> T {
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body reads");
    serde_json::from_slice(&bytes).expect("body is the expected JSON type")
}

fn content_type(response: &Response) -> &str {
    response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
}

async fn post_summary(items: Vec<Item>) -> Response {
    let body = serde_json::to_string(&SummaryRequest { items }).expect("request serializes");
    send(Method::POST, "/api/items/summary", Some(body)).await
}

fn item(id: u64, title: &str, done: bool) -> Item {
    Item {
        id,
        title: title.into(),
        done,
    }
}

async fn assert_problem(response: Response, status: StatusCode, detail_contains: &str) {
    assert_eq!(response.status(), status);
    assert_eq!(content_type(&response), "application/problem+json");
    let problem: Problem = json(response).await;
    assert_eq!(problem.status, status.as_u16());
    assert!(
        problem.detail.contains(detail_contains),
        "detail {:?} should mention {detail_contains:?}",
        problem.detail
    );
}

// --- health ----------------------------------------------------------------------------

#[tokio::test]
async fn health_reports_version_and_environment() {
    let response = send(Method::GET, "/api/health", None).await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(content_type(&response), "application/json");
    let health: HealthResponse = json(response).await;
    assert_eq!(
        health,
        HealthResponse {
            status: "ok".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            environment: "test".into(),
            mode: "preview".into(),
            routes: vec!["/api/health".into(), "/api/items/summary".into()],
        }
    );
}

#[tokio::test]
async fn responses_are_never_cached_or_sniffed() {
    for uri in ["/api/health", "/api/missing"] {
        let response = send(Method::GET, uri, None).await;
        let headers = response.headers();
        assert_eq!(headers[header::CACHE_CONTROL], "no-store", "{uri}");
        assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff", "{uri}");
    }
}

// --- summary ---------------------------------------------------------------------------

#[tokio::test]
async fn summary_counts_the_items() {
    let response = post_summary(vec![item(1, "a", true), item(2, "b", false)]).await;

    assert_eq!(response.status(), StatusCode::OK);
    let summary: ItemSummary = json(response).await;
    assert_eq!(summary, ItemSummary { total: 2, done: 1 });
}

#[tokio::test]
async fn summary_rejects_malformed_json_with_a_problem() {
    let response = send(Method::POST, "/api/items/summary", Some("{not json".into())).await;
    assert_problem(response, StatusCode::BAD_REQUEST, "").await;
}

#[tokio::test]
async fn summary_rejects_a_missing_content_type() {
    let request = Request::post("/api/items/summary")
        .body(Body::from("{}"))
        .expect("request builds");
    let response = router(ApiConfig {
        environment: "test".into(),
        mode: "preview".into(),
    })
    .oneshot(request)
    .await
    .expect("router is infallible");
    assert_problem(response, StatusCode::UNSUPPORTED_MEDIA_TYPE, "").await;
}

#[tokio::test]
async fn summary_rejects_wrong_field_types() {
    let response = send(
        Method::POST,
        "/api/items/summary",
        Some(r#"{"items":[{"id":1}]}"#.into()),
    )
    .await;
    assert_problem(response, StatusCode::UNPROCESSABLE_ENTITY, "items").await;
}

#[tokio::test]
async fn summary_rejects_unknown_fields() {
    let response = send(
        Method::POST,
        "/api/items/summary",
        Some(r#"{"items":[],"extra":1}"#.into()),
    )
    .await;
    assert_problem(response, StatusCode::UNPROCESSABLE_ENTITY, "unknown field").await;
}

#[tokio::test]
async fn summary_rejects_empty_titles() {
    assert_problem(
        post_summary(vec![item(1, "  ", false)]).await,
        StatusCode::UNPROCESSABLE_ENTITY,
        "items[0]",
    )
    .await;
}

#[tokio::test]
async fn summary_rejects_duplicate_ids() {
    assert_problem(
        post_summary(vec![item(7, "one", false), item(7, "two", false)]).await,
        StatusCode::UNPROCESSABLE_ENTITY,
        "duplicate",
    )
    .await;
}

#[tokio::test]
async fn summary_rejects_too_many_items() {
    let items: Vec<Item> = (0..=MAX_ITEMS as u64)
        .map(|i| item(i, "t", false))
        .collect();
    // Under the byte limit, so the item limit is what fails.
    assert!(serde_json::to_vec(&items).expect("serializes").len() < MAX_BODY_BYTES);
    assert_problem(
        post_summary(items).await,
        StatusCode::UNPROCESSABLE_ENTITY,
        "too many items",
    )
    .await;
}

#[tokio::test]
async fn summary_rejects_oversized_bodies() {
    let body = serde_json::json!({ "items": [], "pad": "x".repeat(MAX_BODY_BYTES) }).to_string();
    let response = send(Method::POST, "/api/items/summary", Some(body)).await;
    assert_problem(response, StatusCode::PAYLOAD_TOO_LARGE, "").await;
}

// --- routing ---------------------------------------------------------------------------

#[tokio::test]
async fn unknown_api_routes_are_json_404s() {
    assert_problem(
        send(Method::GET, "/api/nope", None).await,
        StatusCode::NOT_FOUND,
        "no API route",
    )
    .await;
}

#[tokio::test]
async fn wrong_method_is_rejected() {
    let response = send(Method::GET, "/api/items/summary", None).await;
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
}

// --- properties ------------------------------------------------------------------------

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Any valid list gets a 200 whose counts add up.
    #[test]
    fn summary_counts_are_consistent(done in prop::collection::vec(any::<bool>(), 0..50)) {
        let items: Vec<Item> = done.iter().enumerate()
            .map(|(i, &done)| item(i as u64, "title", done))
            .collect();
        let runtime = tokio::runtime::Runtime::new().expect("runtime starts");
        let response = runtime.block_on(post_summary(items));
        prop_assert_eq!(response.status(), StatusCode::OK);
        let summary: ItemSummary = runtime.block_on(json(response));

        prop_assert_eq!(summary.total, done.len());
        prop_assert_eq!(summary.done, done.iter().filter(|&&d| d).count());
    }
}
