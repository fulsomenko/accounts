use crate::layers::LayerConfig;
use crate::routes;
use crate::state::AppState;
use accounting_api::HealthResponse;
use accounting_core::ACCOUNTING_VERSION;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse::ok(state.instance_id, ACCOUNTING_VERSION))
}

pub fn router(state: AppState) -> Router {
    router_with(state, LayerConfig::default())
}

pub fn router_with(state: AppState, config: LayerConfig) -> Router {
    let mut router = Router::new()
        .route("/health", get(health))
        .merge(routes::router())
        .layer(RequestBodyLimitLayer::new(config.body_limit_bytes));
    if let Some(timeout) = config.timeout {
        router = router.layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            timeout,
        ));
    }
    router.layer(TraceLayer::new_for_http()).with_state(state)
}
