use std::sync::Arc;
use std::path::Path;

use accounting_core::AccountingResult;
use accounting_persistence::{SnapshotStorageProviderInner, create_snapshot_provider};
use kanban_persistence::PersistenceStore;

/// Open a storage backend from a file path.
/// Prefers SQLite for `.sqlite`/`.db` files, JSON otherwise.
#[cfg(any(feature = "json", feature = "sqlite"))]
pub async fn open_store(path: &Path) -> AccountingResult<SnapshotStorageProviderInner> {
    let store: Arc<dyn PersistenceStore + Send + Sync> = {
        let path_str = path.to_string_lossy().to_string();

        #[cfg(feature = "sqlite")]
        {
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if ext == "sqlite" || ext == "db" {
                let sqlite = kanban_persistence_sqlite::SqliteStore::open(&path_str)
                    .await
                    .map_err(|e| accounting_core::AccountingError::PersistenceError(e.to_string()))?;
                Arc::new(sqlite) as Arc<dyn PersistenceStore + Send + Sync>
            } else {
                #[cfg(feature = "json")]
                {
                    Arc::new(kanban_persistence_json::JsonFileStore::new(&path_str))
                        as Arc<dyn PersistenceStore + Send + Sync>
                }
                #[cfg(not(feature = "json"))]
                {
                    return Err(accounting_core::AccountingError::Internal {
                        message: "No supported backend for this file extension".into(),
                    });
                }
            }
        }

        #[cfg(all(not(feature = "sqlite"), feature = "json"))]
        {
            Arc::new(kanban_persistence_json::JsonFileStore::new(&path_str))
                as Arc<dyn PersistenceStore + Send + Sync>
        }
    };

    create_snapshot_provider(store).await
}
