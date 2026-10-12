use crate::MemoryBackend;
use accounting_backend::locator::is_memory_locator;
use accounting_backend::{AccountingBackend, BackendFactory};
use accounting_core::AccountingResult;
use async_trait::async_trait;
use std::sync::Arc;

pub struct MemoryBackendFactory;

#[async_trait]
impl BackendFactory for MemoryBackendFactory {
    fn name(&self) -> &str {
        "memory"
    }

    fn matches_locator(&self, locator: &str) -> bool {
        is_memory_locator(locator)
    }

    async fn create(&self, _locator: &str) -> AccountingResult<Arc<dyn AccountingBackend>> {
        Ok(Arc::new(MemoryBackend::new()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_factory_matches_memory_prefix_only() {
        let factory = MemoryBackendFactory;
        assert!(factory.matches_locator("memory:"));
        assert!(factory.matches_locator("memory:x"));
        assert!(!factory.matches_locator("books.sqlite"));
        assert!(!factory.matches_locator("http://h"));
    }

    #[tokio::test]
    async fn test_factory_create_returns_fresh_empty_backend_each_time() {
        let factory = MemoryBackendFactory;
        let a = factory.create("memory:").await.expect("create");
        let b = factory.create("memory:").await.expect("create");
        assert_ne!(a.instance_id(), b.instance_id());
        assert!(a.list_accounts().await.expect("list").is_empty());
        assert!(a.get_settings().await.expect("get").is_none());
    }
}
