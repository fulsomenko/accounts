//! Snapshot-based storage provider backed by `kanban_persistence::PersistenceStore`.
//!
//! The full accounting state is serialised as a JSON blob and stored in
//! whatever backend the kanban `PersistenceStore` implementation uses
//! (JSON file, SQLite, etc.).  On every mutation the whole snapshot is
//! re-serialised and written.  This keeps the persistence layer simple and
//! dependency-free of any SQL or other query language.

use std::sync::Arc;

use accounting_core::{AccountingError, AccountingResult, Decimal};
use accounting_domain::{
    Account, AccountBalance, JournalEntry, JournalEntryStatus, LedgerTransaction,
};
use async_trait::async_trait;
use chrono::NaiveDate;
use kanban_persistence::{PersistenceStore, StoreSnapshot};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::traits::{AccountRepository, JournalEntryRepository, LedgerRepository, StorageProvider};

// ─── Snapshot data ────────────────────────────────────────────────────────────

/// Complete point-in-time state of the accounting system
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct AccountingSnapshot {
    pub accounts: Vec<Account>,
    pub account_balances: Vec<AccountBalance>,
    pub journal_entries: Vec<JournalEntry>,
    pub ledger_transactions: Vec<LedgerTransaction>,
    pub voucher_counter: u64,
}

// ─── Sub-repositories ─────────────────────────────────────────────────────────

pub struct SnapshotAccountRepository {
    state: Arc<RwLock<AccountingSnapshot>>,
    store: Arc<dyn PersistenceStore + Send + Sync>,
    instance_id: Uuid,
}

#[async_trait]
impl AccountRepository for SnapshotAccountRepository {
    async fn find_by_number(&self, account_number: u32) -> AccountingResult<Option<Account>> {
        let state = self.state.read().await;
        Ok(state
            .accounts
            .iter()
            .find(|a| a.account_number == account_number)
            .cloned())
    }

    async fn find_all(&self) -> AccountingResult<Vec<Account>> {
        let state = self.state.read().await;
        Ok(state.accounts.clone())
    }

    async fn find_active(&self) -> AccountingResult<Vec<Account>> {
        let state = self.state.read().await;
        Ok(state
            .accounts
            .iter()
            .filter(|a| a.is_active)
            .cloned()
            .collect())
    }

    async fn create(&self, account: Account) -> AccountingResult<Account> {
        let mut state = self.state.write().await;
        if state
            .accounts
            .iter()
            .any(|a| a.account_number == account.account_number)
        {
            return Err(AccountingError::AccountAlreadyExists {
                account_number: account.account_number,
            });
        }
        let balance = AccountBalance::new(account.account_number, Decimal::ZERO);
        state.account_balances.push(balance);
        state.accounts.push(account.clone());
        drop(state);
        self.save().await?;
        Ok(account)
    }

    async fn update_status(&self, account_number: u32, is_active: bool) -> AccountingResult<()> {
        let mut state = self.state.write().await;
        let account = state
            .accounts
            .iter_mut()
            .find(|a| a.account_number == account_number)
            .ok_or(AccountingError::AccountNotFound { account_number })?;
        account.is_active = is_active;
        drop(state);
        self.save().await
    }

    async fn get_balance(&self, account_number: u32) -> AccountingResult<Option<AccountBalance>> {
        let state = self.state.read().await;
        Ok(state
            .account_balances
            .iter()
            .find(|b| b.account_number == account_number)
            .cloned())
    }

    async fn get_all_balances(&self) -> AccountingResult<Vec<AccountBalance>> {
        let state = self.state.read().await;
        Ok(state.account_balances.clone())
    }

    async fn update_balance(
        &self,
        account_number: u32,
        debit_delta: Decimal,
        credit_delta: Decimal,
    ) -> AccountingResult<()> {
        let mut state = self.state.write().await;
        let balance = state
            .account_balances
            .iter_mut()
            .find(|b| b.account_number == account_number)
            .ok_or(AccountingError::AccountNotFound { account_number })?;
        balance.ytd_debit_total += debit_delta;
        balance.ytd_credit_total += credit_delta;
        balance.current_balance += debit_delta - credit_delta;
        balance.last_transaction_date = Some(chrono::Utc::now());
        balance.updated_at = chrono::Utc::now();
        drop(state);
        self.save().await
    }

    async fn initialize_balance(
        &self,
        account_number: u32,
        opening_balance: Decimal,
    ) -> AccountingResult<()> {
        let mut state = self.state.write().await;
        if let Some(balance) = state
            .account_balances
            .iter_mut()
            .find(|b| b.account_number == account_number)
        {
            balance.opening_balance = opening_balance;
            balance.current_balance = opening_balance;
        }
        drop(state);
        self.save().await
    }

    async fn reset_ytd_totals(&self, account_number: u32) -> AccountingResult<()> {
        let mut state = self.state.write().await;
        if let Some(balance) = state
            .account_balances
            .iter_mut()
            .find(|b| b.account_number == account_number)
        {
            balance.ytd_debit_total = Decimal::ZERO;
            balance.ytd_credit_total = Decimal::ZERO;
        }
        drop(state);
        self.save().await
    }
}

impl SnapshotAccountRepository {
    async fn save(&self) -> AccountingResult<()> {
        let state = self.state.read().await;
        let data = serde_json::to_vec(&*state)
            .map_err(|e| AccountingError::SerializationError(e.to_string()))?;
        let snapshot = StoreSnapshot {
            data,
            metadata: kanban_persistence::PersistenceMetadata::new(self.instance_id),
        };
        drop(state);
        self.store
            .save(snapshot)
            .await
            .map_err(|e| AccountingError::PersistenceError(e.to_string()))?;
        Ok(())
    }
}

// ─── JournalEntry Repository impl ─────────────────────────────────────────────

pub struct SnapshotJournalEntryRepository {
    state: Arc<RwLock<AccountingSnapshot>>,
    store: Arc<dyn PersistenceStore + Send + Sync>,
    instance_id: Uuid,
}

#[async_trait]
impl JournalEntryRepository for SnapshotJournalEntryRepository {
    async fn create(&self, entry: JournalEntry) -> AccountingResult<JournalEntry> {
        let mut state = self.state.write().await;
        state.journal_entries.push(entry.clone());
        drop(state);
        self.save().await?;
        Ok(entry)
    }

    async fn find_by_id(&self, journal_id: Uuid) -> AccountingResult<Option<JournalEntry>> {
        let state = self.state.read().await;
        Ok(state
            .journal_entries
            .iter()
            .find(|e| e.journal_id == journal_id)
            .cloned())
    }

    async fn find_by_voucher_number(
        &self,
        voucher_number: &str,
    ) -> AccountingResult<Option<JournalEntry>> {
        let state = self.state.read().await;
        Ok(state
            .journal_entries
            .iter()
            .find(|e| e.voucher_number == voucher_number)
            .cloned())
    }

    async fn find_all(&self) -> AccountingResult<Vec<JournalEntry>> {
        let state = self.state.read().await;
        Ok(state.journal_entries.clone())
    }

    async fn find_by_date_range(
        &self,
        start: NaiveDate,
        end: NaiveDate,
    ) -> AccountingResult<Vec<JournalEntry>> {
        let state = self.state.read().await;
        Ok(state
            .journal_entries
            .iter()
            .filter(|e| e.entry_date >= start && e.entry_date <= end)
            .cloned()
            .collect())
    }

    async fn update_status(
        &self,
        journal_id: Uuid,
        status: JournalEntryStatus,
        modified_by: &str,
    ) -> AccountingResult<()> {
        let mut state = self.state.write().await;
        let entry = state
            .journal_entries
            .iter_mut()
            .find(|e| e.journal_id == journal_id)
            .ok_or(AccountingError::JournalEntryNotFound {
                journal_id: journal_id.to_string(),
            })?;
        entry.status = status;
        entry.modified_by = Some(modified_by.to_string());
        entry.modified_at = Some(chrono::Utc::now());
        drop(state);
        self.save().await
    }

    async fn mark_as_reversed(
        &self,
        journal_id: Uuid,
        reversed_by_id: Uuid,
        modified_by: &str,
    ) -> AccountingResult<()> {
        let mut state = self.state.write().await;
        let entry = state
            .journal_entries
            .iter_mut()
            .find(|e| e.journal_id == journal_id)
            .ok_or(AccountingError::JournalEntryNotFound {
                journal_id: journal_id.to_string(),
            })?;
        entry.is_reversed = true;
        entry.reversed_by = Some(reversed_by_id);
        entry.status = JournalEntryStatus::Reversed;
        entry.modified_by = Some(modified_by.to_string());
        entry.modified_at = Some(chrono::Utc::now());
        drop(state);
        self.save().await
    }

    async fn next_voucher_number(&self) -> AccountingResult<String> {
        let mut state = self.state.write().await;
        state.voucher_counter += 1;
        let number = format!("V{:06}", state.voucher_counter);
        drop(state);
        self.save().await?;
        Ok(number)
    }

    async fn count_by_status(&self, status: JournalEntryStatus) -> AccountingResult<u64> {
        let state = self.state.read().await;
        Ok(state
            .journal_entries
            .iter()
            .filter(|e| e.status == status)
            .count() as u64)
    }
}

impl SnapshotJournalEntryRepository {
    async fn save(&self) -> AccountingResult<()> {
        let state = self.state.read().await;
        let data = serde_json::to_vec(&*state)
            .map_err(|e| AccountingError::SerializationError(e.to_string()))?;
        let snapshot = StoreSnapshot {
            data,
            metadata: kanban_persistence::PersistenceMetadata::new(self.instance_id),
        };
        drop(state);
        self.store
            .save(snapshot)
            .await
            .map_err(|e| AccountingError::PersistenceError(e.to_string()))?;
        Ok(())
    }
}

// ─── Ledger Repository impl ───────────────────────────────────────────────────

pub struct SnapshotLedgerRepository {
    state: Arc<RwLock<AccountingSnapshot>>,
    store: Arc<dyn PersistenceStore + Send + Sync>,
    instance_id: Uuid,
}

#[async_trait]
impl LedgerRepository for SnapshotLedgerRepository {
    async fn create_transaction(
        &self,
        transaction: LedgerTransaction,
    ) -> AccountingResult<LedgerTransaction> {
        let mut state = self.state.write().await;
        state.ledger_transactions.push(transaction.clone());
        drop(state);
        self.save().await?;
        Ok(transaction)
    }

    async fn create_batch(
        &self,
        transactions: Vec<LedgerTransaction>,
    ) -> AccountingResult<Vec<LedgerTransaction>> {
        let mut state = self.state.write().await;
        state.ledger_transactions.extend(transactions.clone());
        drop(state);
        self.save().await?;
        Ok(transactions)
    }

    async fn find_by_id(
        &self,
        transaction_id: Uuid,
    ) -> AccountingResult<Option<LedgerTransaction>> {
        let state = self.state.read().await;
        Ok(state
            .ledger_transactions
            .iter()
            .find(|t| t.transaction_id == transaction_id)
            .cloned())
    }

    async fn find_by_account(
        &self,
        account_number: u32,
        start: Option<NaiveDate>,
        end: Option<NaiveDate>,
    ) -> AccountingResult<Vec<LedgerTransaction>> {
        let state = self.state.read().await;
        Ok(state
            .ledger_transactions
            .iter()
            .filter(|t| {
                t.account_number == account_number
                    && start.is_none_or(|s| t.transaction_date >= s)
                    && end.is_none_or(|e| t.transaction_date <= e)
            })
            .cloned()
            .collect())
    }

    async fn find_by_journal_id(
        &self,
        journal_id: Uuid,
    ) -> AccountingResult<Vec<LedgerTransaction>> {
        let state = self.state.read().await;
        Ok(state
            .ledger_transactions
            .iter()
            .filter(|t| t.journal_id == journal_id)
            .cloned()
            .collect())
    }

    async fn find_by_date_range(
        &self,
        start: NaiveDate,
        end: NaiveDate,
    ) -> AccountingResult<Vec<LedgerTransaction>> {
        let state = self.state.read().await;
        Ok(state
            .ledger_transactions
            .iter()
            .filter(|t| t.transaction_date >= start && t.transaction_date <= end)
            .cloned()
            .collect())
    }

    async fn get_current_balance(&self, account_number: u32) -> AccountingResult<Decimal> {
        let state = self.state.read().await;
        let balance: Decimal = state
            .ledger_transactions
            .iter()
            .filter(|t| t.account_number == account_number && !t.is_reversed)
            .map(|t| t.debit_amount - t.credit_amount)
            .sum();
        Ok(balance)
    }

    async fn mark_as_reversed(
        &self,
        journal_id: Uuid,
        reversed_by_ids: Vec<Uuid>,
    ) -> AccountingResult<()> {
        let mut state = self.state.write().await;
        for tx in state
            .ledger_transactions
            .iter_mut()
            .filter(|t| t.journal_id == journal_id)
        {
            tx.is_reversed = true;
            if let Some(&rev_id) = reversed_by_ids.first() {
                tx.reversed_by_transaction = Some(rev_id);
            }
        }
        drop(state);
        self.save().await
    }
}

impl SnapshotLedgerRepository {
    async fn save(&self) -> AccountingResult<()> {
        let state = self.state.read().await;
        let data = serde_json::to_vec(&*state)
            .map_err(|e| AccountingError::SerializationError(e.to_string()))?;
        let snapshot = StoreSnapshot {
            data,
            metadata: kanban_persistence::PersistenceMetadata::new(self.instance_id),
        };
        drop(state);
        self.store
            .save(snapshot)
            .await
            .map_err(|e| AccountingError::PersistenceError(e.to_string()))?;
        Ok(())
    }
}

// ─── StorageProvider impl ─────────────────────────────────────────────────────

/// Shared container holding sub-repositories
pub struct SnapshotStorageProviderInner {
    accounts: SnapshotAccountRepository,
    journal_entries: SnapshotJournalEntryRepository,
    ledger: SnapshotLedgerRepository,
}

impl SnapshotStorageProviderInner {
    pub fn new(
        state: Arc<RwLock<AccountingSnapshot>>,
        store: Arc<dyn PersistenceStore + Send + Sync>,
        instance_id: Uuid,
    ) -> Self {
        Self {
            accounts: SnapshotAccountRepository {
                state: Arc::clone(&state),
                store: Arc::clone(&store),
                instance_id,
            },
            journal_entries: SnapshotJournalEntryRepository {
                state: Arc::clone(&state),
                store: Arc::clone(&store),
                instance_id,
            },
            ledger: SnapshotLedgerRepository {
                state,
                store,
                instance_id,
            },
        }
    }
}

impl StorageProvider for SnapshotStorageProviderInner {
    fn accounts(&self) -> &dyn AccountRepository {
        &self.accounts
    }

    fn journal_entries(&self) -> &dyn JournalEntryRepository {
        &self.journal_entries
    }

    fn ledger(&self) -> &dyn LedgerRepository {
        &self.ledger
    }
}

/// Convenience constructor
pub async fn create_snapshot_provider(
    store: Arc<dyn PersistenceStore + Send + Sync>,
) -> AccountingResult<SnapshotStorageProviderInner> {
    let instance_id = Uuid::new_v4();
    let state = if store.exists().await {
        let (snapshot, _meta) = store
            .load()
            .await
            .map_err(|e| AccountingError::PersistenceError(e.to_string()))?;
        let accounting: AccountingSnapshot = serde_json::from_slice(&snapshot.data)
            .map_err(|e| AccountingError::SerializationError(e.to_string()))?;
        accounting
    } else {
        let mut initial = AccountingSnapshot {
            accounts: accounting_domain::default_bas_accounts(),
            ..Default::default()
        };
        for account in &initial.accounts {
            initial
                .account_balances
                .push(AccountBalance::new(account.account_number, Decimal::ZERO));
        }
        initial
    };

    let state = Arc::new(RwLock::new(state));
    Ok(SnapshotStorageProviderInner::new(state, store, instance_id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use accounting_domain::{
        Account, AccountType, CreateJournalEntryInput, CreateJournalEntryLineInput,
        JournalEntryService,
    };

    async fn make_store() -> SnapshotStorageProviderInner {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("test.json").to_string_lossy().to_string();
        // TempDir must outlive the store; leak it for the test duration
        std::mem::forget(dir);
        let json_store = kanban_persistence_json::JsonFileStore::new(&path);
        create_snapshot_provider(Arc::new(json_store))
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn test_create_snapshot_provider_seeds_bas_accounts() {
        let store = make_store().await;
        let accounts = store.accounts().find_all().await.unwrap();
        assert!(!accounts.is_empty(), "should seed default BAS accounts");
    }

    #[tokio::test]
    async fn test_account_repository_create_and_find() {
        let store = make_store().await;
        let account = Account::new(9999, "Test konto", AccountType::Assets);
        let created = store.accounts().create(account).await.unwrap();
        assert_eq!(created.account_number, 9999);

        let found = store.accounts().find_by_number(9999).await.unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().account_name, "Test konto");
    }

    #[tokio::test]
    async fn test_account_repository_create_duplicate_returns_error() {
        let store = make_store().await;
        let account = Account::new(9998, "Dup konto", AccountType::Assets);
        store.accounts().create(account.clone()).await.unwrap();
        let result = store.accounts().create(account).await;
        assert!(matches!(
            result,
            Err(AccountingError::AccountAlreadyExists { .. })
        ));
    }

    #[tokio::test]
    async fn test_journal_entry_repository_create_and_find_by_id() {
        let store = make_store().await;
        use chrono::NaiveDate;
        let input = CreateJournalEntryInput {
            entry_date: NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(),
            description: "Test".into(),
            reference: None,
            created_by: "test".into(),
            lines: vec![
                CreateJournalEntryLineInput {
                    account_number: 1930,
                    account_name: "Bankkonto".into(),
                    debit_amount: Some(Decimal::new(500, 0)),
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
                    credit_amount: Some(Decimal::new(500, 0)),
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
        let voucher_number = store.journal_entries().next_voucher_number().await.unwrap();
        let entry = JournalEntryService::create(input, voucher_number).unwrap();
        let saved = store.journal_entries().create(entry).await.unwrap();
        let found = store
            .journal_entries()
            .find_by_id(saved.journal_id)
            .await
            .unwrap();
        assert!(found.is_some());
    }

    #[tokio::test]
    async fn test_journal_entry_repository_next_voucher_number_increments() {
        let store = make_store().await;
        let v1 = store.journal_entries().next_voucher_number().await.unwrap();
        let v2 = store.journal_entries().next_voucher_number().await.unwrap();
        assert_ne!(v1, v2, "voucher numbers should increment");
        assert_eq!(v1, "V000001");
        assert_eq!(v2, "V000002");
    }

    #[tokio::test]
    async fn test_ledger_repository_create_and_find_by_account() {
        use accounting_domain::LedgerTransaction;
        use chrono::NaiveDate;
        let store = make_store().await;
        let tx = LedgerTransaction {
            transaction_id: Uuid::new_v4(),
            journal_id: Uuid::new_v4(),
            voucher_number: "V000001".into(),
            account_number: 1930,
            transaction_date: NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(),
            description: "Bank debit".into(),
            reference: None,
            debit_amount: Decimal::new(1000, 0),
            credit_amount: Decimal::ZERO,
            running_balance: Decimal::new(1000, 0),
            cost_center: None,
            project_code: None,
            vat_code: None,
            vat_amount: None,
            currency: "SEK".into(),
            exchange_rate: None,
            created_by: "test".into(),
            created_at: chrono::Utc::now(),
            is_reversed: false,
            reversed_by_transaction: None,
        };
        store.ledger().create_transaction(tx).await.unwrap();
        let results = store
            .ledger()
            .find_by_account(1930, None, None)
            .await
            .unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].account_number, 1930);
    }
}
