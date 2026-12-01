//! JSON API for the site, served under `/api/*` by the Cloudflare Worker.
//!
//! The routes are a plain [`axum::Router`], so they run and are tested natively
//! (`tests/api_tests.rs`); only `worker.rs` touches the Workers runtime. Static pages never
//! reach this code: `wrangler.toml` serves `target/site` first and runs the Worker only for
//! `/api/*`.
#![warn(missing_docs)]

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State, rejection::JsonRejection},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use shared::{
    ItemCollection,
    api::{HealthResponse, ItemSummary, MAX_BODY_BYTES, Problem, validate_collection},
};

#[cfg(target_arch = "wasm32")]
mod worker;

/// Settings the router needs from its host (the Worker environment, or a test).
#[derive(Debug, Clone)]
pub struct ApiConfig {
    /// Deployment environment reported by `/api/health`.
    pub environment: String,
}

/// Builds the API router. Every route lives under `/api`.
pub fn router(config: ApiConfig) -> Router {
    let api = Router::new()
        .route("/health", get(health))
        .route("/items/summary", post(summarize))
        .fallback(not_found)
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES));
    Router::new()
        .nest("/api", api)
        .fallback(not_found)
        .layer(axum::middleware::map_response(api_headers))
        .with_state(config)
}

async fn health(State(config): State<ApiConfig>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        environment: config.environment,
    })
}

async fn summarize(
    body: Result<Json<ItemCollection>, JsonRejection>,
) -> Result<Json<ItemSummary>, ApiError> {
    let Json(collection) = body?;
    validate_collection(&collection).map_err(ApiError::Invalid)?;
    Ok(Json(ItemSummary::from(&collection)))
}

async fn not_found() -> ApiError {
    ApiError::NotFound
}

/// API responses are per-request data: never cache them, never let browsers sniff them.
async fn api_headers(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

/// Every error the API returns, rendered as `application/problem+json`.
#[derive(Debug)]
pub enum ApiError {
    /// The body was not valid JSON for the endpoint, or was too large.
    BadRequest(JsonRejection),
    /// The body parsed but broke a validation rule.
    Invalid(String),
    /// No route matched.
    NotFound,
}

impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        Self::BadRequest(rejection)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, detail) = match self {
            // The rejection already knows the right status (400, 413, 415, 422).
            Self::BadRequest(rejection) => (rejection.status(), rejection.body_text()),
            Self::Invalid(reason) => (StatusCode::UNPROCESSABLE_ENTITY, reason),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "no API route matches this path".into(),
            ),
        };
        let problem = Problem {
            kind: "about:blank".into(),
            title: status.canonical_reason().unwrap_or("Error").into(),
            status: status.as_u16(),
            detail,
        };
        let mut response = (status, Json(problem)).into_response();
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/problem+json"),
        );
        response
    }
}
