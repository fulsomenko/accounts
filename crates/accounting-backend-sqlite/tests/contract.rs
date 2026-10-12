use accounting_backend::AccountingBackend;
use accounting_backend_sqlite::SqliteBackend;
use std::sync::Arc;

async fn sqlite_backend() -> Arc<dyn AccountingBackend> {
    let dir = tempfile::tempdir().expect("tempdir").keep();
    Arc::new(
        SqliteBackend::open(dir.join("contract.sqlite"))
            .await
            .expect("open sqlite"),
    )
}

accounting_backend_memory::backend_contract_tests!(sqlite_backend);
accounting_backend_memory::backend_import_contract_tests!(sqlite_backend);
