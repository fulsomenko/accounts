mod common;

use accounting_backend::{AccountingBackend, BackendRegistry, CompatibilityNotice};
use accounting_backend_http::{HttpBackend, HttpBackendFactory};
use accounting_backend_memory::MemoryBackend;
use accounting_core::{AccountingError, ACCOUNTING_VERSION};
use accounting_server::test_helpers::{memory_state, TestServer};
use axum::routing::get;
use axum::{Json, Router};
use common::{health_json, spawn_stub};

fn health_stub(version: Option<&'static str>) -> Router {
    Router::new().route(
        "/health",
        get(move || async move { Json(health_json(version)) }),
    )
}

#[test]
fn test_default_compatibility_notice_is_none_for_memory_backend() {
    let backend = MemoryBackend::new();
    let dynamic: &dyn AccountingBackend = &backend;
    assert_eq!(dynamic.compatibility_notice(), None);
}

#[tokio::test]
async fn test_probe_against_live_server_succeeds_without_notice() {
    let server = TestServer::start(memory_state()).await;
    let backend = HttpBackend::new(&server.base_url()).unwrap();
    backend.probe().await.unwrap();
    assert_eq!(backend.compatibility_notice(), None);
}

#[tokio::test]
async fn test_probe_against_older_server_records_older_server_notice() {
    let url = spawn_stub(health_stub(Some("0.0.1"))).await;
    let backend = HttpBackend::new(&url).unwrap();
    backend.probe().await.unwrap();
    assert_eq!(
        backend.compatibility_notice(),
        Some(CompatibilityNotice::OlderServer {
            url,
            server_version: "0.0.1".to_string(),
            client_version: ACCOUNTING_VERSION.to_string(),
        })
    );
}

#[tokio::test]
async fn test_probe_against_server_without_version_records_unknown_version_notice() {
    let url = spawn_stub(health_stub(None)).await;
    let backend = HttpBackend::new(&url).unwrap();
    backend.probe().await.unwrap();
    assert_eq!(
        backend.compatibility_notice(),
        Some(CompatibilityNotice::UnknownServerVersion {
            url,
            reported: None,
            client_version: ACCOUNTING_VERSION.to_string(),
        })
    );
}

#[tokio::test]
async fn test_probe_against_non_health_body_returns_storage_corrupt() {
    let router = Router::new().route("/health", get(|| async { "not json" }));
    let url = spawn_stub(router).await;
    let err = HttpBackend::new(&url).unwrap().probe().await.unwrap_err();
    assert!(matches!(err, AccountingError::StorageCorrupt(_)), "{err:?}");
}

#[tokio::test]
async fn test_probe_against_dead_server_returns_storage_unavailable() {
    let err = HttpBackend::new("http://127.0.0.1:1")
        .unwrap()
        .probe()
        .await
        .unwrap_err();
    assert!(
        matches!(err, AccountingError::StorageUnavailable { .. }),
        "{err:?}"
    );
}

#[tokio::test]
async fn test_open_context_over_http_url_probes_and_succeeds() {
    let server = TestServer::start(memory_state()).await;
    let mut registry = BackendRegistry::new();
    registry.register(Box::new(HttpBackendFactory));
    let ctx = accounting_service::open_context(&server.base_url(), &registry)
        .await
        .unwrap();
    assert_eq!(ctx.backend().backend_name(), "http");
}
