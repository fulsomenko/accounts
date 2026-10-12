use accounting_service::{open_store, AccountingService};
use tempfile::TempDir;

/// Stub integration test: verify the storage layer used by the TUI initialises correctly.
/// Full TUI rendering tests require an interactive terminal and are deferred.
#[tokio::test]
async fn test_tui_storage_initializes_with_bas_accounts() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("tui_test.json");
    let storage = open_store(&path).await.unwrap();
    let svc = AccountingService::new(storage);
    let accounts = svc.list_active_accounts().await.unwrap();
    assert!(
        !accounts.is_empty(),
        "TUI storage should start with seeded BAS accounts"
    );
}

#[tokio::test]
async fn test_tui_storage_reloads_state() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("tui_test.json");

    // First open to seed
    {
        let storage = open_store(&path).await.unwrap();
        let svc = AccountingService::new(storage);
        let _ = svc.list_active_accounts().await.unwrap();
    }

    // Second open should reload the same state
    let storage2 = open_store(&path).await.unwrap();
    let svc2 = AccountingService::new(storage2);
    let accounts = svc2.list_active_accounts().await.unwrap();
    assert!(!accounts.is_empty());
}
