use crate::HttpBackend;
use accounting_backend::{locator::scheme_of, AccountingBackend, BackendFactory};
use accounting_core::AccountingResult;
use async_trait::async_trait;
use std::sync::Arc;

pub struct HttpBackendFactory;

#[async_trait]
impl BackendFactory for HttpBackendFactory {
    fn name(&self) -> &str {
        "http"
    }

    fn matches_locator(&self, locator: &str) -> bool {
        has_http_scheme(locator)
    }

    fn is_remote(&self) -> bool {
        true
    }

    async fn create(&self, locator: &str) -> AccountingResult<Arc<dyn AccountingBackend>> {
        Ok(Arc::new(HttpBackend::new(locator)?))
    }
}

pub(crate) fn has_http_scheme(locator: &str) -> bool {
    scheme_of(locator)
        .is_some_and(|s| s.eq_ignore_ascii_case("http") || s.eq_ignore_ascii_case("https"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_matches_http_and_https_case_insensitively() {
        let f = HttpBackendFactory;
        assert!(f.matches_locator("http://127.0.0.1:5178"));
        assert!(f.matches_locator("https://example.com"));
        assert!(f.matches_locator("HTTPS://example.com"));
    }

    #[test]
    fn test_does_not_match_paths_memory_or_other_schemes() {
        let f = HttpBackendFactory;
        assert!(!f.matches_locator("ledger.sqlite"));
        assert!(!f.matches_locator("memory:"));
        assert!(!f.matches_locator("ftp://host"));
        assert!(!f.matches_locator("http:/host"));
    }

    #[test]
    fn test_factory_is_remote_and_named_http() {
        assert!(HttpBackendFactory.is_remote());
        assert_eq!(HttpBackendFactory.name(), "http");
    }

    #[tokio::test]
    async fn test_create_rejects_non_http_locator() {
        assert!(HttpBackendFactory.create("ledger.sqlite").await.is_err());
    }
}
