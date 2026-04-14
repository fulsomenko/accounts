use accounting_core::{AccountingResult, Decimal};
use accounting_domain::{
    Account, AccountBalance, JournalEntry, JournalEntryStatus, LedgerTransaction,
};
use async_trait::async_trait;
use chrono::NaiveDate;
use uuid::Uuid;

// ─── Account Repository ───────────────────────────────────────────────────────

#[async_trait]
pub trait AccountRepository: Send + Sync {
    async fn find_by_number(&self, account_number: u32) -> AccountingResult<Option<Account>>;
    async fn find_all(&self) -> AccountingResult<Vec<Account>>;
    async fn find_active(&self) -> AccountingResult<Vec<Account>>;
    async fn create(&self, account: Account) -> AccountingResult<Account>;
    async fn update_status(&self, account_number: u32, is_active: bool) -> AccountingResult<()>;
    async fn get_balance(&self, account_number: u32) -> AccountingResult<Option<AccountBalance>>;
    async fn get_all_balances(&self) -> AccountingResult<Vec<AccountBalance>>;
    async fn update_balance(
        &self,
        account_number: u32,
        debit_delta: Decimal,
        credit_delta: Decimal,
    ) -> AccountingResult<()>;
    async fn initialize_balance(
        &self,
        account_number: u32,
        opening_balance: Decimal,
    ) -> AccountingResult<()>;
    async fn reset_ytd_totals(&self, account_number: u32) -> AccountingResult<()>;
}

// ─── Journal Entry Repository ─────────────────────────────────────────────────

#[async_trait]
pub trait JournalEntryRepository: Send + Sync {
    async fn create(&self, entry: JournalEntry) -> AccountingResult<JournalEntry>;
    async fn find_by_id(&self, journal_id: Uuid) -> AccountingResult<Option<JournalEntry>>;
    async fn find_by_voucher_number(
        &self,
        voucher_number: &str,
    ) -> AccountingResult<Option<JournalEntry>>;
    async fn find_all(&self) -> AccountingResult<Vec<JournalEntry>>;
    async fn find_by_date_range(
        &self,
        start: NaiveDate,
        end: NaiveDate,
    ) -> AccountingResult<Vec<JournalEntry>>;
    async fn update_status(
        &self,
        journal_id: Uuid,
        status: JournalEntryStatus,
        modified_by: &str,
    ) -> AccountingResult<()>;
    async fn mark_as_reversed(
        &self,
        journal_id: Uuid,
        reversed_by_id: Uuid,
        modified_by: &str,
    ) -> AccountingResult<()>;
    async fn next_voucher_number(&self) -> AccountingResult<String>;
    async fn count_by_status(&self, status: JournalEntryStatus) -> AccountingResult<u64>;
}

// ─── Ledger Repository ────────────────────────────────────────────────────────

#[async_trait]
pub trait LedgerRepository: Send + Sync {
    async fn create_transaction(
        &self,
        transaction: LedgerTransaction,
    ) -> AccountingResult<LedgerTransaction>;
    async fn create_batch(
        &self,
        transactions: Vec<LedgerTransaction>,
    ) -> AccountingResult<Vec<LedgerTransaction>>;
    async fn find_by_id(
        &self,
        transaction_id: Uuid,
    ) -> AccountingResult<Option<LedgerTransaction>>;
    async fn find_by_account(
        &self,
        account_number: u32,
        start: Option<NaiveDate>,
        end: Option<NaiveDate>,
    ) -> AccountingResult<Vec<LedgerTransaction>>;
    async fn find_by_journal_id(
        &self,
        journal_id: Uuid,
    ) -> AccountingResult<Vec<LedgerTransaction>>;
    async fn find_by_date_range(
        &self,
        start: NaiveDate,
        end: NaiveDate,
    ) -> AccountingResult<Vec<LedgerTransaction>>;
    async fn get_current_balance(&self, account_number: u32) -> AccountingResult<Decimal>;
    async fn mark_as_reversed(
        &self,
        journal_id: Uuid,
        reversed_by_ids: Vec<Uuid>,
    ) -> AccountingResult<()>;
}

// ─── Storage Provider ─────────────────────────────────────────────────────────

/// Single point of access to all accounting repositories.
/// Services depend on this trait, not on concrete implementations.
pub trait StorageProvider: Send + Sync {
    fn accounts(&self) -> &dyn AccountRepository;
    fn journal_entries(&self) -> &dyn JournalEntryRepository;
    fn ledger(&self) -> &dyn LedgerRepository;
}
