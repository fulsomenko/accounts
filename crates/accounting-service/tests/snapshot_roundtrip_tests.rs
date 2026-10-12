use accounting_core::Decimal;
use accounting_domain::{AccountType, CreateJournalEntryInput, CreateJournalEntryLineInput};
use accounting_service::{open_store, AccountingService};
use chrono::NaiveDate;

#[tokio::test]
async fn test_snapshot_saves_and_reloads_accounts() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("accounting.json");

    // Write data
    {
        let storage = open_store(&path).await.unwrap();
        let svc = AccountingService::new(storage);
        svc.create_account(9980, "Reload test", AccountType::Assets)
            .await
            .unwrap();
    }

    // Reload and verify
    let storage2 = open_store(&path).await.unwrap();
    let svc2 = AccountingService::new(storage2);
    let accounts = svc2.list_accounts().await.unwrap();
    assert!(
        accounts.iter().any(|a| a.account_number == 9980),
        "account should persist across reload"
    );
}

#[tokio::test]
async fn test_snapshot_saves_and_reloads_journal_entries() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("accounting.json");

    let entry_id;

    // Write
    {
        let storage = open_store(&path).await.unwrap();
        let svc = AccountingService::new(storage);
        let input = CreateJournalEntryInput {
            entry_date: NaiveDate::from_ymd_opt(2024, 3, 1).unwrap(),
            description: "Roundtrip test".into(),
            reference: None,
            created_by: "tester".into(),
            lines: vec![
                CreateJournalEntryLineInput {
                    account_number: 1930,
                    account_name: "Bankkonto".into(),
                    debit_amount: Some(Decimal::new(250, 0)),
                    credit_amount: None,
                    description: "Debit".into(),
                    cost_center: None,
                    project_code: None,
                    vat_code: None,
                    vat_amount: None,
                    currency: Some("SEK".into()),
                    exchange_rate: None,
                },
                CreateJournalEntryLineInput {
                    account_number: 3001,
                    account_name: "Försäljning".into(),
                    debit_amount: None,
                    credit_amount: Some(Decimal::new(250, 0)),
                    description: "Credit".into(),
                    cost_center: None,
                    project_code: None,
                    vat_code: None,
                    vat_amount: None,
                    currency: Some("SEK".into()),
                    exchange_rate: None,
                },
            ],
        };
        let entry = svc.create_journal_entry(input).await.unwrap();
        entry_id = entry.journal_id;
    }

    // Reload and verify
    let storage2 = open_store(&path).await.unwrap();
    let svc2 = AccountingService::new(storage2);
    let entry = svc2.get_journal_entry(entry_id).await.unwrap();
    assert_eq!(entry.description, "Roundtrip test");
    assert_eq!(entry.total_amount, Decimal::new(250, 0));
}

#[tokio::test]
async fn test_open_store_sqlite_path_returns_invalid_input() {
    let dir = tempfile::TempDir::new().unwrap();
    for name in ["books.sqlite", "books.db"] {
        let err = open_store(&dir.path().join(name)).await.err();
        assert!(
            matches!(
                err,
                Some(accounting_core::AccountingError::InvalidInput { .. })
            ),
            "{name}: expected InvalidInput, got {err:?}"
        );
    }
}
