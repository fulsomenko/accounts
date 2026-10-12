use accounting_core::Decimal;
use accounting_service::{open_store, AccountingService};
use tempfile::TempDir;

async fn fresh_service() -> (
    AccountingService<accounting_persistence::SnapshotStorageProviderInner>,
    TempDir,
) {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("mcp_test.json");
    let storage = open_store(&path).await.unwrap();
    (AccountingService::new(storage), dir)
}

/// Verify the service backing the MCP server returns accounts as a serialisable list.
#[tokio::test]
async fn test_mcp_list_accounts_returns_json_array() {
    let (svc, _dir) = fresh_service().await;
    let accounts = svc.list_active_accounts().await.unwrap();

    // Simulate what the MCP list_accounts tool does: serialize to JSON
    let json = serde_json::to_string(&accounts).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert!(
        parsed.is_array(),
        "accounts should serialize to a JSON array"
    );
    assert!(
        !parsed.as_array().unwrap().is_empty(),
        "array should contain default BAS accounts"
    );
}

/// Verify balance lookup for a known default account.
#[tokio::test]
async fn test_mcp_get_account_balance_known_account() {
    let (svc, _dir) = fresh_service().await;
    // Account 1930 (Bankkonto) is seeded by default
    let balance = svc.get_account_balance(1930).await.unwrap();
    assert!(
        balance.is_some(),
        "account 1930 should have a balance record"
    );
    let b = balance.unwrap();
    assert_eq!(b.account_number, 1930);
    assert_eq!(
        b.current_balance,
        Decimal::ZERO,
        "fresh account should start at zero"
    );
}
