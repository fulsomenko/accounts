use std::path::Path;
use std::sync::Arc;

use accounting_core::{AccountingError, AccountingResult};
use accounting_persistence::{create_snapshot_provider, SnapshotStorageProviderInner};
use kanban_persistence::PersistenceStore;
use kanban_persistence_json::JsonFileStore;

/// Open the JSON snapshot store at `path`.
///
/// `.sqlite` and `.db` paths are rejected: the snapshot-over-SQLite backend
/// was removed and the relational SQLite adapter is not wired in yet.
pub async fn open_store(path: &Path) -> AccountingResult<SnapshotStorageProviderInner> {
    if matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("sqlite" | "db")
    ) {
        return Err(AccountingError::InvalidInput {
            message: format!(
                "{} is a SQLite path; only JSON data files are supported until the SQLite backend lands",
                path.display()
            ),
        });
    }
    let store: Arc<dyn PersistenceStore + Send + Sync> =
        Arc::new(JsonFileStore::new(path.to_string_lossy().as_ref()));
    create_snapshot_provider(store).await
}
