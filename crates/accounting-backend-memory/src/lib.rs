#![deny(clippy::await_holding_lock)]

mod accounts;
mod audit;
pub mod factory;
mod settings;
mod state;
mod vouchers;
mod years;

#[cfg(feature = "test-helpers")]
pub mod contract;

pub use factory::MemoryBackendFactory;

use accounting_backend::{AccountingBackend, StorageError, StorageResult};
use accounting_core::AccountingResult;
use async_trait::async_trait;
use state::State;
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};
use uuid::Uuid;

/// Reference in-memory backend; all state lives behind one lock and is lost on drop.
pub struct MemoryBackend {
    state: RwLock<State>,
    instance_id: Uuid,
}

impl MemoryBackend {
    pub fn new() -> Self {
        Self::with_instance_id(Uuid::new_v4())
    }

    pub fn with_instance_id(id: Uuid) -> Self {
        Self {
            state: RwLock::new(State::default()),
            instance_id: id,
        }
    }

    pub(crate) fn read(&self) -> StorageResult<RwLockReadGuard<'_, State>> {
        self.state
            .read()
            .map_err(|e| StorageError::Unavailable(format!("state lock poisoned (read): {e}")))
    }

    pub(crate) fn write(&self) -> StorageResult<RwLockWriteGuard<'_, State>> {
        self.state
            .write()
            .map_err(|e| StorageError::Unavailable(format!("state lock poisoned (write): {e}")))
    }
}

impl Default for MemoryBackend {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AccountingBackend for MemoryBackend {
    async fn probe(&self) -> AccountingResult<()> {
        self.read().map(|_| ()).map_err(Into::into)
    }

    fn instance_id(&self) -> Uuid {
        self.instance_id
    }

    fn backend_name(&self) -> &'static str {
        "memory"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use accounting_core::AccountingError;
    use std::sync::Arc;

    #[test]
    fn test_memory_backend_is_object_safe() {
        let _: Arc<dyn AccountingBackend> = Arc::new(MemoryBackend::new());
    }

    #[tokio::test]
    async fn test_poisoned_lock_maps_to_unavailable() {
        let backend = Arc::new(MemoryBackend::new());
        let held = Arc::clone(&backend);
        let _ = std::thread::spawn(move || {
            let _guard = held.write().expect("write guard");
            panic!("poison the lock");
        })
        .join();
        let err = backend.probe().await.expect_err("poisoned");
        assert!(
            matches!(err, AccountingError::StorageUnavailable { .. }),
            "{err}"
        );
    }
}
