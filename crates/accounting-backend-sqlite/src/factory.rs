use crate::SqliteBackend;
use accounting_backend::locator::{file_extension, is_memory_locator, is_remote_locator};
use accounting_backend::{AccountingBackend, BackendFactory};
use accounting_core::AccountingResult;
use async_trait::async_trait;
use std::sync::Arc;

pub struct SqliteBackendFactory;

#[async_trait]
impl BackendFactory for SqliteBackendFactory {
    fn name(&self) -> &str {
        "sqlite"
    }

    fn matches_locator(&self, locator: &str) -> bool {
        !is_remote_locator(locator)
            && !is_memory_locator(locator)
            && matches!(
                file_extension(locator).as_deref(),
                Some("sqlite" | "sqlite3" | "db")
            )
    }

    async fn create(&self, locator: &str) -> AccountingResult<Arc<dyn AccountingBackend>> {
        Ok(Arc::new(SqliteBackend::open(locator).await?))
    }
}
