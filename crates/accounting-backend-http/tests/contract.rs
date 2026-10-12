use accounting_backend::AccountingBackend;
use accounting_backend_http::HttpBackend;
use accounting_server::test_helpers::{memory_state, spawn_detached};
use std::sync::Arc;

async fn http_backend() -> Arc<dyn AccountingBackend> {
    let base_url = spawn_detached(memory_state()).await;
    Arc::new(HttpBackend::new(&base_url).expect("valid test url"))
}

accounting_backend_memory::backend_contract_tests!(http_backend);
