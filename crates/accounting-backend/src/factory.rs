use accounting_core::{AccountingError, AccountingResult};
use async_trait::async_trait;
use std::sync::Arc;

use crate::stores::AccountingBackend;

/// Turns a locator into a backend.
///
/// | Locator | Factory | Rule |
/// |---|---|---|
/// | `memory:` or `memory:<anything>` | memory | `is_memory_locator` |
/// | `http://...`, `https://...` | http | `scheme_of` is `http` or `https` |
/// | path ending `.sqlite`, `.sqlite3`, `.db` (ASCII case-insensitive) | sqlite | not remote, not memory, `file_extension` in {sqlite, sqlite3, db} |
/// | anything else (incl. `.json`) | none | `BackendRegistry::open` returns `InvalidInput` listing registered names |
#[async_trait]
pub trait BackendFactory: Send + Sync {
    /// "memory", "sqlite", "http".
    fn name(&self) -> &str;
    fn matches_locator(&self, locator: &str) -> bool;
    fn is_remote(&self) -> bool {
        false
    }
    async fn create(&self, locator: &str) -> AccountingResult<Arc<dyn AccountingBackend>>;
}

#[derive(Default)]
pub struct BackendRegistry {
    factories: Vec<Box<dyn BackendFactory>>,
}

impl BackendRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, factory: Box<dyn BackendFactory>) {
        self.factories.push(factory);
    }

    pub fn is_empty(&self) -> bool {
        self.factories.is_empty()
    }

    pub fn names(&self) -> Vec<&str> {
        self.factories.iter().map(|f| f.name()).collect()
    }

    /// First registration wins.
    pub fn for_name(&self, name: &str) -> Option<&dyn BackendFactory> {
        self.factories
            .iter()
            .map(|f| f.as_ref())
            .find(|f| f.name() == name)
    }

    /// First registration whose `matches_locator` is true.
    pub fn for_locator(&self, locator: &str) -> Option<&dyn BackendFactory> {
        self.factories
            .iter()
            .map(|f| f.as_ref())
            .find(|f| f.matches_locator(locator))
    }

    /// for_locator -> create -> probe.
    pub async fn open(&self, locator: &str) -> AccountingResult<Arc<dyn AccountingBackend>> {
        let Some(factory) = self.for_locator(locator) else {
            return Err(AccountingError::InvalidInput {
                message: format!(
                    "no backend for locator '{locator}' (registered: {})",
                    self.names().join(", ")
                ),
            });
        };
        let backend = factory.create(locator).await?;
        backend.probe().await?;
        Ok(backend)
    }
}
