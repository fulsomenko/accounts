use accounting_core::{AccountingError, AccountingResult, Decimal};
use accounting_domain::{
    Account, AccountBalance, AccountType, CreateJournalEntryInput, JournalEntry,
    JournalEntryService, JournalEntryStatus, LedgerTransaction,
};
use accounting_persistence::StorageProvider;
use chrono::{NaiveDate, Utc};
use uuid::Uuid;

/// High-level accounting service wrapping a `StorageProvider`.
///
/// This is the primary entry-point for all accounting operations performed
/// by the CLI, TUI, and MCP server.
pub struct AccountingService<S: StorageProvider> {
    storage: S,
}

impl<S: StorageProvider> AccountingService<S> {
    pub fn new(storage: S) -> Self {
        Self { storage }
    }

    /// Expose the underlying storage for use by auxiliary services.
    pub fn storage(&self) -> &S {
        &self.storage
    }

    // ── Accounts ─────────────────────────────────────────────────────────────

    pub async fn list_accounts(&self) -> AccountingResult<Vec<Account>> {
        self.storage.accounts().find_all().await
    }

    pub async fn list_active_accounts(&self) -> AccountingResult<Vec<Account>> {
        self.storage.accounts().find_active().await
    }

    pub async fn get_account(&self, account_number: u32) -> AccountingResult<Account> {
        self.storage
            .accounts()
            .find_by_number(account_number)
            .await?
            .ok_or(AccountingError::AccountNotFound { account_number })
    }

    pub async fn create_account(
        &self,
        account_number: u32,
        account_name: impl Into<String>,
        account_type: AccountType,
    ) -> AccountingResult<Account> {
        let account = Account::new(account_number, account_name, account_type);
        self.storage.accounts().create(account).await
    }

    pub async fn get_account_balance(
        &self,
        account_number: u32,
    ) -> AccountingResult<Option<AccountBalance>> {
        self.storage.accounts().get_balance(account_number).await
    }

    pub async fn list_account_balances(&self) -> AccountingResult<Vec<AccountBalance>> {
        self.storage.accounts().get_all_balances().await
    }

    // ── Journal Entries ───────────────────────────────────────────────────────

    pub async fn create_journal_entry(
        &self,
        input: CreateJournalEntryInput,
    ) -> AccountingResult<JournalEntry> {
        let voucher_number = self
            .storage
            .journal_entries()
            .next_voucher_number()
            .await?;

        let entry = JournalEntryService::create(input, voucher_number)?;
        let saved = self.storage.journal_entries().create(entry).await?;

        // Update account balances
        for line in &saved.lines {
            self.storage
                .accounts()
                .update_balance(line.account_number, line.debit_amount, line.credit_amount)
                .await?;
        }

        Ok(saved)
    }

    pub async fn post_journal_entry(
        &self,
        journal_id: Uuid,
        posted_by: &str,
    ) -> AccountingResult<JournalEntry> {
        let entry = self
            .storage
            .journal_entries()
            .find_by_id(journal_id)
            .await?
            .ok_or(AccountingError::JournalEntryNotFound {
                journal_id: journal_id.to_string(),
            })?;

        if entry.status != JournalEntryStatus::Draft {
            return Err(AccountingError::InvalidStatusTransition {
                from: entry.status.to_string(),
                to: "posted".into(),
            });
        }

        self.storage
            .journal_entries()
            .update_status(journal_id, JournalEntryStatus::Posted, posted_by)
            .await?;

        // Post ledger transactions
        let mut transactions = Vec::new();
        for line in &entry.lines {
            let running_balance = self
                .storage
                .ledger()
                .get_current_balance(line.account_number)
                .await?;

            let tx = LedgerTransaction {
                transaction_id: Uuid::new_v4(),
                journal_id,
                voucher_number: entry.voucher_number.clone(),
                account_number: line.account_number,
                transaction_date: entry.entry_date,
                description: line.description.clone(),
                reference: entry.reference.clone(),
                debit_amount: line.debit_amount,
                credit_amount: line.credit_amount,
                running_balance: running_balance + line.debit_amount - line.credit_amount,
                cost_center: line.cost_center.clone(),
                project_code: line.project_code.clone(),
                vat_code: line.vat_code.clone(),
                vat_amount: line.vat_amount,
                currency: line.currency.clone(),
                exchange_rate: line.exchange_rate,
                created_by: posted_by.to_string(),
                created_at: Utc::now(),
                is_reversed: false,
                reversed_by_transaction: None,
            };
            transactions.push(tx);
        }
        self.storage.ledger().create_batch(transactions).await?;

        self.storage
            .journal_entries()
            .find_by_id(journal_id)
            .await?
            .ok_or(AccountingError::JournalEntryNotFound {
                journal_id: journal_id.to_string(),
            })
    }

    pub async fn list_journal_entries(&self) -> AccountingResult<Vec<JournalEntry>> {
        self.storage.journal_entries().find_all().await
    }

    pub async fn get_journal_entry(&self, journal_id: Uuid) -> AccountingResult<JournalEntry> {
        self.storage
            .journal_entries()
            .find_by_id(journal_id)
            .await?
            .ok_or(AccountingError::JournalEntryNotFound {
                journal_id: journal_id.to_string(),
            })
    }

    pub async fn list_journal_entries_by_date(
        &self,
        start: NaiveDate,
        end: NaiveDate,
    ) -> AccountingResult<Vec<JournalEntry>> {
        self.storage
            .journal_entries()
            .find_by_date_range(start, end)
            .await
    }

    // ── Ledger ────────────────────────────────────────────────────────────────

    pub async fn get_account_transactions(
        &self,
        account_number: u32,
        start: Option<NaiveDate>,
        end: Option<NaiveDate>,
    ) -> AccountingResult<Vec<LedgerTransaction>> {
        self.storage
            .ledger()
            .find_by_account(account_number, start, end)
            .await
    }

    pub async fn get_running_balance(&self, account_number: u32) -> AccountingResult<Decimal> {
        self.storage.ledger().get_current_balance(account_number).await
    }
}
