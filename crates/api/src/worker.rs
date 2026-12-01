//! Cloudflare Workers entry point: hands each request to the axum router.

use tower_service::Service;
use worker::{Context, Env, HttpRequest, event};

use crate::{ApiConfig, router};

#[event(fetch)]
async fn fetch(
    req: HttpRequest,
    env: Env,
    _ctx: Context,
) -> worker::Result<axum::http::Response<axum::body::Body>> {
    let environment = env
        .var("ENVIRONMENT")
        .map_or_else(|_| "unknown".into(), |v| v.to_string());
    Ok(router(ApiConfig { environment }).call(req).await?)
}
