use accounting_core::Decimal;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::account::AccountType;

/// A posted transaction in the general ledger
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerTransaction {
    pub transaction_id: Uuid,
    pub journal_id: Uuid,
    pub voucher_number: String,
    pub account_number: u32,
    pub transaction_date: NaiveDate,
    pub description: String,
    pub reference: Option<String>,
    pub debit_amount: Decimal,
    pub credit_amount: Decimal,
    pub running_balance: Decimal,
    pub cost_center: Option<String>,
    pub project_code: Option<String>,
    pub vat_code: Option<String>,
    pub vat_amount: Option<Decimal>,
    pub currency: String,
    pub exchange_rate: Option<Decimal>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub is_reversed: bool,
    pub reversed_by_transaction: Option<Uuid>,
}

/// Aggregated account view in the ledger
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerAccount {
    pub account_number: u32,
    pub account_name: String,
    pub account_type: AccountType,
    pub opening_balance: Decimal,
    pub period_debits: Decimal,
    pub period_credits: Decimal,
    pub closing_balance: Decimal,
    pub transactions: Vec<LedgerTransaction>,
}

impl LedgerAccount {
    pub fn net_change(&self) -> Decimal {
        self.period_debits - self.period_credits
    }
}

/// Trial balance — summarised balances for all accounts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrialBalance {
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub accounts: Vec<TrialBalanceLine>,
    pub total_debits: Decimal,
    pub total_credits: Decimal,
    pub generated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrialBalanceLine {
    pub account_number: u32,
    pub account_name: String,
    pub account_type: AccountType,
    pub opening_balance: Decimal,
    pub period_debits: Decimal,
    pub period_credits: Decimal,
    pub closing_balance: Decimal,
}

/// Balance sheet (tillgångar, skulder, eget kapital)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalanceSheet {
    pub as_of_date: NaiveDate,
    pub total_assets: Decimal,
    pub total_liabilities: Decimal,
    pub total_equity: Decimal,
    pub assets: Vec<TrialBalanceLine>,
    pub liabilities: Vec<TrialBalanceLine>,
    pub equity: Vec<TrialBalanceLine>,
    pub generated_at: DateTime<Utc>,
}

impl BalanceSheet {
    /// Balance sheet should balance: assets = liabilities + equity
    pub fn is_balanced(&self) -> bool {
        self.total_assets == self.total_liabilities + self.total_equity
    }
}

/// Income statement (resultaträkning)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncomeStatement {
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub total_revenue: Decimal,
    pub total_expenses: Decimal,
    pub net_income: Decimal,
    pub revenue_lines: Vec<TrialBalanceLine>,
    pub expense_lines: Vec<TrialBalanceLine>,
    pub generated_at: DateTime<Utc>,
}

/// Account activity summary for a period
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountActivity {
    pub account_number: u32,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub opening_balance: Decimal,
    pub period_debits: Decimal,
    pub period_credits: Decimal,
    pub closing_balance: Decimal,
    pub transaction_count: u64,
}
