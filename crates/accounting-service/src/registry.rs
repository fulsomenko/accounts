use crate::context::AccountingContext;
use crate::system::{SystemClock, UuidIdGen};
use accounting_backend::BackendRegistry;
use accounting_core::AccountingResult;
use std::sync::Arc;

/// Opens the backend `locator` names and wraps it with the system clock and
/// uuid ids. Performs no writes: a fresh store stays empty until `initialize`.
pub async fn open_context(
    locator: &str,
    registry: &BackendRegistry,
) -> AccountingResult<AccountingContext> {
    let backend = registry.open(locator).await?;
    Ok(AccountingContext::new(
        backend,
        Arc::new(SystemClock),
        Arc::new(UuidIdGen),
    ))
}

/// A registry holding every backend compiled in, sqlite first, then memory.
#[cfg_attr(
    not(any(feature = "sqlite", feature = "memory", feature = "http")),
    allow(unused_mut)
)]
pub fn default_registry() -> BackendRegistry {
    let mut registry = BackendRegistry::new();
    #[cfg(feature = "sqlite")]
    registry.register(Box::new(accounting_backend_sqlite::SqliteBackendFactory));
    #[cfg(feature = "memory")]
    registry.register(Box::new(accounting_backend_memory::MemoryBackendFactory));
    #[cfg(feature = "http")]
    registry.register(Box::new(accounting_backend_http::HttpBackendFactory));
    registry
}
