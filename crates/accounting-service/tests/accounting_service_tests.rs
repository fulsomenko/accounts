use accounting_core::AccountingError;
use accounting_core::Decimal;
use accounting_domain::{AccountType, CreateJournalEntryInput, CreateJournalEntryLineInput};
use accounting_service::{open_store, AccountingService};
use chrono::NaiveDate;
use tempfile::TempDir;

async fn fresh_service() -> (
    AccountingService<accounting_persistence::SnapshotStorageProviderInner>,
    TempDir,
) {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("accounting.json");
    let storage = open_store(&path).await.unwrap();
    (AccountingService::new(storage), dir)
}

fn balanced_input() -> CreateJournalEntryInput {
    CreateJournalEntryInput {
        entry_date: NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(),
        description: "Test sale".into(),
        reference: None,
        created_by: "testuser".into(),
        lines: vec![
            CreateJournalEntryLineInput {
                account_number: 1930,
                account_name: "Bankkonto".into(),
                debit_amount: Some(Decimal::new(1000, 0)),
                credit_amount: None,
                description: "Bank debit".into(),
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
                credit_amount: Some(Decimal::new(1000, 0)),
                description: "Revenue credit".into(),
                cost_center: None,
                project_code: None,
                vat_code: None,
                vat_amount: None,
                currency: Some("SEK".into()),
                exchange_rate: None,
            },
        ],
    }
}

#[tokio::test]
async fn test_list_accounts_returns_bas_defaults() {
    let (svc, _dir) = fresh_service().await;
    let accounts = svc.list_active_accounts().await.unwrap();
    assert!(!accounts.is_empty(), "should return seeded BAS accounts");
}

#[tokio::test]
async fn test_create_account_appears_in_list() {
    let (svc, _dir) = fresh_service().await;
    svc.create_account(9990, "Test konto", AccountType::Assets)
        .await
        .unwrap();
    let accounts = svc.list_accounts().await.unwrap();
    assert!(accounts.iter().any(|a| a.account_number == 9990));
}

#[tokio::test]
async fn test_create_account_duplicate_returns_error() {
    let (svc, _dir) = fresh_service().await;
    svc.create_account(9991, "Unique konto", AccountType::Assets)
        .await
        .unwrap();
    let result = svc
        .create_account(9991, "Duplicate konto", AccountType::Assets)
        .await;
    assert!(matches!(
        result,
        Err(AccountingError::AccountAlreadyExists { .. })
    ));
}

#[tokio::test]
async fn test_create_journal_entry_balanced_succeeds() {
    let (svc, _dir) = fresh_service().await;
    let entry = svc.create_journal_entry(balanced_input()).await.unwrap();
    assert!(!entry.journal_id.is_nil());
    assert_eq!(entry.total_amount, Decimal::new(1000, 0));
}

#[tokio::test]
async fn test_post_journal_entry_moves_to_posted() {
    use accounting_domain::JournalEntryStatus;
    let (svc, _dir) = fresh_service().await;
    let entry = svc.create_journal_entry(balanced_input()).await.unwrap();
    let posted = svc
        .post_journal_entry(entry.journal_id, "admin")
        .await
        .unwrap();
    assert_eq!(posted.status, JournalEntryStatus::Posted);
}

#[tokio::test]
async fn test_post_journal_entry_updates_account_balances() {
    let (svc, _dir) = fresh_service().await;
    let entry = svc.create_journal_entry(balanced_input()).await.unwrap();
    svc.post_journal_entry(entry.journal_id, "admin")
        .await
        .unwrap();

    let bank_balance = svc.get_account_balance(1930).await.unwrap();
    // After create_journal_entry the balance is updated too (before posting)
    assert!(bank_balance.is_some());
    let b = bank_balance.unwrap();
    assert!(
        b.ytd_debit_total >= Decimal::new(1000, 0),
        "bank should have debit recorded"
    );
}

#[tokio::test]
async fn test_list_journal_entries_by_date_filters_correctly() {
    let (svc, _dir) = fresh_service().await;
    svc.create_journal_entry(balanced_input()).await.unwrap();

    let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
    let end = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
    let entries = svc.list_journal_entries_by_date(start, end).await.unwrap();
    assert_eq!(entries.len(), 1);

    // Outside range should return nothing
    let start2 = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
    let end2 = NaiveDate::from_ymd_opt(2023, 12, 31).unwrap();
    let empty = svc
        .list_journal_entries_by_date(start2, end2)
        .await
        .unwrap();
    assert!(empty.is_empty());
}
