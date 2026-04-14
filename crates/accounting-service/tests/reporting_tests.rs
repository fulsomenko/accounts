use accounting_core::Decimal;
use accounting_domain::{CreateJournalEntryInput, CreateJournalEntryLineInput};
use accounting_persistence::SnapshotStorageProviderInner;
use accounting_service::{open_store, AccountingService, ReportingService};
use chrono::NaiveDate;
use tempfile::TempDir;

async fn fresh_service() -> (AccountingService<SnapshotStorageProviderInner>, TempDir) {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("accounting.json");
    let storage = open_store(&path).await.unwrap();
    (AccountingService::new(storage), dir)
}

#[tokio::test]
async fn test_trial_balance_empty_has_zero_totals() {
    let (svc, _dir) = fresh_service().await;
    let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
    let end = NaiveDate::from_ymd_opt(2024, 12, 31).unwrap();
    let reporting = ReportingService::new(svc.storage());
    let tb = reporting.generate_trial_balance(start, end).await.unwrap();
    assert_eq!(tb.total_debits, Decimal::ZERO);
    assert_eq!(tb.total_credits, Decimal::ZERO);
}

#[tokio::test]
async fn test_balance_sheet_produces_structured_report() {
    let (svc, _dir) = fresh_service().await;
    let as_of = NaiveDate::from_ymd_opt(2024, 12, 31).unwrap();
    let reporting = ReportingService::new(svc.storage());
    let bs = reporting.generate_balance_sheet(as_of).await.unwrap();
    // With no transactions, totals should all be zero
    assert_eq!(bs.total_assets, Decimal::ZERO);
    assert_eq!(bs.total_liabilities, Decimal::ZERO);
    assert_eq!(bs.total_equity, Decimal::ZERO);
}

#[tokio::test]
async fn test_income_statement_net_income_is_revenue_minus_expenses() {
    let (svc, _dir) = fresh_service().await;
    let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
    let end = NaiveDate::from_ymd_opt(2024, 12, 31).unwrap();
    let reporting = ReportingService::new(svc.storage());
    let is = reporting.generate_income_statement(start, end).await.unwrap();
    assert_eq!(is.net_income, is.total_revenue - is.total_expenses);
}
