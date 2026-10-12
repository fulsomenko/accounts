mod accounts;
mod conversions;
mod factory;
mod fiscal_years;
mod settings_audit;
mod transport;
mod version_check;
mod vouchers;

pub use factory::HttpBackendFactory;

use accounting_api::HealthResponse;
use accounting_backend::{AccountingBackend, CompatibilityNotice, StorageError};
use accounting_core::{AccountingError, AccountingResult, ACCOUNTING_VERSION};
use async_trait::async_trait;
use std::sync::Mutex;
use std::time::Duration;
use transport::transport_error;
use uuid::Uuid;

/// `AccountingBackend` that forwards every port call to a remote accounting-server.
pub struct HttpBackend {
    base_url: String,
    client: reqwest::Client,
    instance_id: Uuid,
    compatibility: Mutex<Option<CompatibilityNotice>>,
}

impl HttpBackend {
    /// `http://` or `https://` only; a trailing `/` is stripped.
    pub fn new(base_url: &str) -> AccountingResult<Self> {
        if !factory::has_http_scheme(base_url) {
            return Err(AccountingError::InvalidInput {
                message: format!("expected an http:// or https:// url, got '{base_url}'"),
            });
        }
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| StorageError::Unavailable(format!("building the http client: {e}")))?;
        Ok(Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            client,
            instance_id: Uuid::new_v4(),
            compatibility: Mutex::new(None),
        })
    }

    pub(crate) fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }

    pub(crate) fn client(&self) -> &reqwest::Client {
        &self.client
    }
}

#[async_trait]
impl AccountingBackend for HttpBackend {
    async fn probe(&self) -> AccountingResult<()> {
        let url = self.url("/health");
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| transport_error(&url, &e))?;
        if !resp.status().is_success() {
            let status = resp.status();
            return Err(StorageError::Unavailable(format!("{url} returned HTTP {status}")).into());
        }
        let health: HealthResponse = resp
            .json()
            .await
            .map_err(|e| StorageError::Corrupt(format!("decoding the response of {url}: {e}")))?;
        let notice = version_check::compatibility_notice(
            &self.base_url,
            health.version.as_deref(),
            ACCOUNTING_VERSION,
        );
        if let Some(n) = &notice {
            tracing::warn!("{n}");
        }
        *self.compatibility.lock().unwrap_or_else(|e| e.into_inner()) = notice;
        Ok(())
    }

    fn instance_id(&self) -> Uuid {
        self.instance_id
    }

    fn backend_name(&self) -> &'static str {
        "http"
    }

    fn compatibility_notice(&self) -> Option<CompatibilityNotice> {
        self.compatibility
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_normalizes_trailing_slash() {
        let backend = HttpBackend::new("http://host:5178/").unwrap();
        assert_eq!(backend.url("/health"), "http://host:5178/health");
    }

    #[test]
    fn test_new_rejects_non_http_scheme() {
        for bad in ["ftp://host", "ledger.sqlite", "memory:", "host:80"] {
            assert!(
                matches!(
                    HttpBackend::new(bad),
                    Err(AccountingError::InvalidInput { .. })
                ),
                "{bad}"
            );
        }
    }

    #[test]
    fn test_new_accepts_uppercase_scheme() {
        assert!(HttpBackend::new("HTTP://host").is_ok());
        assert!(HttpBackend::new("HTTPS://host").is_ok());
    }

    #[test]
    fn test_new_mints_nonnil_instance_id() {
        let a = HttpBackend::new("http://host").unwrap();
        let b = HttpBackend::new("http://host").unwrap();
        assert!(!a.instance_id().is_nil());
        assert_ne!(a.instance_id(), b.instance_id());
    }

    #[test]
    fn test_backend_name_is_http() {
        assert_eq!(
            HttpBackend::new("http://host").unwrap().backend_name(),
            "http"
        );
    }

    #[test]
    fn test_http_backend_is_object_safe_as_accounting_backend() {
        let backend: std::sync::Arc<dyn AccountingBackend> =
            std::sync::Arc::new(HttpBackend::new("http://host").unwrap());
        assert_eq!(backend.backend_name(), "http");
    }
}
