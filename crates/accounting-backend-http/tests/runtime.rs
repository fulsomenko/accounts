use accounting_backend::{AccountStore, AccountingBackend};
use accounting_backend_http::HttpBackend;
use accounting_server::test_helpers::{memory_state, spawn_detached};

#[tokio::test(flavor = "current_thread")]
async fn test_backend_works_on_a_current_thread_runtime() {
    let url = spawn_detached(memory_state()).await;
    let backend = HttpBackend::new(&url).unwrap();
    backend.probe().await.unwrap();
    assert!(backend.list_accounts().await.unwrap().is_empty());
}

#[tokio::test]
async fn test_dropping_the_backend_inside_a_runtime_does_not_panic() {
    let url = spawn_detached(memory_state()).await;
    let backend = HttpBackend::new(&url).unwrap();
    backend.probe().await.unwrap();
    drop(backend);
}
