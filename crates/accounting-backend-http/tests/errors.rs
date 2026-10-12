mod common;

use accounting_backend::{AccountStore, PostedFilter, VoucherStore};
use accounting_backend_http::HttpBackend;
use accounting_backend_memory::contract::fixture;
use accounting_backend_memory::MemoryBackend;
use accounting_core::AccountingError;
use accounting_domain::audit::AuditKind;
use accounting_domain::voucher::VoucherLine;
use accounting_domain::{Amount, VoucherId};
use accounting_server::test_helpers::{memory_state, TestServer};
use axum::http::StatusCode;
use axum::routing::get;
use axum::Router;
use common::spawn_stub;
use uuid::Uuid;

async fn seeded_http() -> (TestServer, HttpBackend) {
    let server = TestServer::start(memory_state()).await;
    let backend = HttpBackend::new(&server.base_url()).unwrap();
    fixture::seed(&backend, &*fixture::ids()).await;
    (server, backend)
}

#[tokio::test]
async fn test_unbalanced_post_returns_the_identical_invalid_input_error() {
    let (_server, http) = seeded_http().await;
    let memory = MemoryBackend::new();
    fixture::seed(&memory, &*fixture::ids()).await;
    let ids = fixture::ids();
    let mut draft = fixture::draft(&*ids, "A", fixture::d(2026, 3, 1), 6110, 1930, 1000);
    draft
        .lines
        .push(VoucherLine::debit(fixture::acct(6110), Amount::from_ore(1)));
    let over_http = fixture::post(&http, &*ids, draft.clone())
        .await
        .unwrap_err();
    let direct = fixture::post(&memory, &*ids, draft).await.unwrap_err();
    assert_eq!(over_http, direct);
    assert!(matches!(over_http, AccountingError::InvalidInput { .. }));
}

#[tokio::test]
async fn test_duplicate_account_returns_storage_conflict_variant() {
    let (_server, http) = seeded_http().await;
    let ids = fixture::ids();
    let event = fixture::event(&*ids, AuditKind::SettingsChanged);
    let err = http
        .create_account(fixture::account(1930, "Again"), event)
        .await
        .unwrap_err();
    assert!(
        matches!(err, AccountingError::StorageConflict { .. }),
        "{err:?}"
    );
}

#[tokio::test]
async fn test_unreachable_server_returns_storage_unavailable_with_url() {
    let err = HttpBackend::new("http://127.0.0.1:1")
        .unwrap()
        .list_accounts()
        .await
        .unwrap_err();
    match err {
        AccountingError::StorageUnavailable { reason } => assert!(reason.contains("127.0.0.1:1")),
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn test_non_api_error_body_returns_storage_corrupt() {
    let router = Router::new().route(
        "/v1/accounts",
        get(|| async { (StatusCode::INTERNAL_SERVER_ERROR, "boom") }),
    );
    let url = spawn_stub(router).await;
    let err = HttpBackend::new(&url)
        .unwrap()
        .list_accounts()
        .await
        .unwrap_err();
    assert!(matches!(err, AccountingError::StorageCorrupt(_)), "{err:?}");
}

#[tokio::test]
async fn test_route_missing_404_returns_unsupported_not_none() {
    let router = Router::new().route("/health", get(|| async { "ok" }));
    let url = spawn_stub(router).await;
    let err = HttpBackend::new(&url)
        .unwrap()
        .get_posted(VoucherId::from(Uuid::from_u128(1)))
        .await
        .unwrap_err();
    assert!(
        matches!(err, AccountingError::StorageUnsupported { .. }),
        "{err:?}"
    );
}

#[tokio::test]
async fn test_get_posted_unknown_id_returns_none() {
    let (_server, http) = seeded_http().await;
    let found = http
        .get_posted(VoucherId::from(Uuid::new_v4()))
        .await
        .unwrap();
    assert_eq!(found, None);
    assert!(http
        .list_posted(&PostedFilter::default())
        .await
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn test_undecodable_success_body_returns_storage_corrupt() {
    let router = Router::new().route(
        "/v1/vouchers/{id}",
        get(|| async { axum::Json(serde_json::json!({"nope": 1})) }),
    );
    let url = spawn_stub(router).await;
    let err = HttpBackend::new(&url)
        .unwrap()
        .get_posted(VoucherId::from(Uuid::from_u128(1)))
        .await
        .unwrap_err();
    assert!(matches!(err, AccountingError::StorageCorrupt(_)), "{err:?}");
}

#[tokio::test]
async fn test_import_posted_returns_storage_unsupported() {
    let http = HttpBackend::new("http://127.0.0.1:1").unwrap();
    let ids = fixture::ids();
    let clock = fixture::clock();
    let meta = accounting_backend::PostingMeta {
        posted_by: fixture::ACTOR,
        clock: &clock,
        ids: &*ids,
    };
    let err = http.import_posted(vec![], meta).await.unwrap_err();
    match err {
        AccountingError::StorageUnsupported { operation } => assert_eq!(operation, "import_posted"),
        other => panic!("{other:?}"),
    }
}
