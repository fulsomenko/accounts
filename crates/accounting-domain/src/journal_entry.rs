use accounting_core::{AccountingError, AccountingResult, Decimal};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Lifecycle states for journal entries
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JournalEntryStatus {
    Draft,
    Pending,
    Posted,
    Reversed,
}

impl std::fmt::Display for JournalEntryStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JournalEntryStatus::Draft => write!(f, "draft"),
            JournalEntryStatus::Pending => write!(f, "pending"),
            JournalEntryStatus::Posted => write!(f, "posted"),
            JournalEntryStatus::Reversed => write!(f, "reversed"),
        }
    }
}

/// One line in a journal entry (debit or credit to an account)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntryLine {
    pub line_id: Uuid,
    pub journal_id: Uuid,
    pub account_number: u32,
    pub account_name: String,
    pub debit_amount: Decimal,
    pub credit_amount: Decimal,
    pub description: String,
    pub cost_center: Option<String>,
    pub project_code: Option<String>,
    pub vat_code: Option<String>,
    pub vat_amount: Option<Decimal>,
    pub currency: String,
    pub exchange_rate: Option<Decimal>,
    pub line_order: u32,
}

/// A complete double-entry journal entry (voucher)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntry {
    pub journal_id: Uuid,
    pub voucher_number: String,
    pub entry_date: NaiveDate,
    pub description: String,
    pub reference: Option<String>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub modified_by: Option<String>,
    pub modified_at: Option<DateTime<Utc>>,
    pub is_reversed: bool,
    pub reversed_by: Option<Uuid>,
    pub status: JournalEntryStatus,
    pub lines: Vec<JournalEntryLine>,
    pub total_amount: Decimal,
}

impl JournalEntry {
    /// Validate that debits equal credits (double-entry invariant)
    pub fn validate_balance(&self) -> AccountingResult<()> {
        let total_debits: Decimal = self.lines.iter().map(|l| l.debit_amount).sum();
        let total_credits: Decimal = self.lines.iter().map(|l| l.credit_amount).sum();
        if total_debits != total_credits {
            return Err(AccountingError::ImbalancedJournalEntry {
                debits: total_debits.to_string(),
                credits: total_credits.to_string(),
            });
        }
        Ok(())
    }

    /// Returns true if the entry can be modified
    pub fn is_editable(&self) -> bool {
        self.status == JournalEntryStatus::Draft
    }

    /// Returns the net amount (sum of debit sides)
    pub fn net_amount(&self) -> Decimal {
        self.lines.iter().map(|l| l.debit_amount).sum()
    }
}

/// Input for creating a journal entry
#[derive(Debug, Clone)]
pub struct CreateJournalEntryInput {
    pub entry_date: NaiveDate,
    pub description: String,
    pub reference: Option<String>,
    pub created_by: String,
    pub lines: Vec<CreateJournalEntryLineInput>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use accounting_core::Decimal;
    use chrono::NaiveDate;
    use uuid::Uuid;

    fn make_line(debit: i64, credit: i64) -> JournalEntryLine {
        JournalEntryLine {
            line_id: Uuid::new_v4(),
            journal_id: Uuid::new_v4(),
            account_number: 1930,
            account_name: "Bankkonto".into(),
            debit_amount: Decimal::new(debit, 0),
            credit_amount: Decimal::new(credit, 0),
            description: "test".into(),
            cost_center: None,
            project_code: None,
            vat_code: None,
            vat_amount: None,
            currency: "SEK".into(),
            exchange_rate: None,
            line_order: 0,
        }
    }

    fn make_entry(lines: Vec<JournalEntryLine>) -> JournalEntry {
        JournalEntry {
            journal_id: Uuid::new_v4(),
            voucher_number: "V000001".into(),
            entry_date: NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(),
            description: "Test entry".into(),
            reference: None,
            created_by: "test".into(),
            created_at: chrono::Utc::now(),
            modified_by: None,
            modified_at: None,
            is_reversed: false,
            reversed_by: None,
            status: JournalEntryStatus::Draft,
            lines: lines.clone(),
            total_amount: lines.iter().map(|l| l.debit_amount).sum(),
        }
    }

    #[test]
    fn test_journal_entry_validate_balance_passes_for_balanced_entry() {
        let lines = vec![make_line(1000, 0), make_line(0, 1000)];
        let entry = make_entry(lines);
        assert!(entry.validate_balance().is_ok());
    }

    #[test]
    fn test_journal_entry_validate_balance_fails_for_imbalanced_entry() {
        let lines = vec![make_line(1000, 0), make_line(0, 900)];
        let entry = make_entry(lines);
        assert!(entry.validate_balance().is_err());
    }

    #[test]
    fn test_journal_entry_is_editable_returns_true_for_draft() {
        let entry = make_entry(vec![make_line(100, 100)]);
        assert!(entry.is_editable());
    }

    #[test]
    fn test_journal_entry_is_editable_returns_false_for_posted() {
        let mut entry = make_entry(vec![make_line(100, 100)]);
        entry.status = JournalEntryStatus::Posted;
        assert!(!entry.is_editable());
    }

    #[test]
    fn test_journal_entry_net_amount_equals_debit_sum() {
        let lines = vec![make_line(500, 0), make_line(300, 0), make_line(0, 800)];
        let entry = make_entry(lines);
        assert_eq!(entry.net_amount(), Decimal::new(800, 0));
    }
}

/// Input for one line of a journal entry
#[derive(Debug, Clone)]
pub struct CreateJournalEntryLineInput {
    pub account_number: u32,
    pub account_name: String,
    pub debit_amount: Option<Decimal>,
    pub credit_amount: Option<Decimal>,
    pub description: String,
    pub cost_center: Option<String>,
    pub project_code: Option<String>,
    pub vat_code: Option<String>,
    pub vat_amount: Option<Decimal>,
    pub currency: Option<String>,
    pub exchange_rate: Option<Decimal>,
}
