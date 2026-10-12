use accounting_core::{AccountingError, AccountingResult, Decimal};
use chrono::NaiveDate;
use uuid::Uuid;

use crate::journal_entry::{
    CreateJournalEntryInput, CreateJournalEntryLineInput, JournalEntry, JournalEntryLine,
    JournalEntryStatus,
};

/// Pure service for creating and validating journal entries
pub struct JournalEntryService;

impl JournalEntryService {
    pub fn create(
        input: CreateJournalEntryInput,
        voucher_number: String,
    ) -> AccountingResult<JournalEntry> {
        if input.lines.is_empty() {
            return Err(AccountingError::InvalidInput {
                message: "Journal entry must have at least one line".into(),
            });
        }

        let lines: Vec<JournalEntryLine> = input
            .lines
            .into_iter()
            .enumerate()
            .map(|(i, l)| Self::build_line(Uuid::new_v4(), l, i as u32))
            .collect();

        let total_debits: Decimal = lines.iter().map(|l| l.debit_amount).sum();
        let total_credits: Decimal = lines.iter().map(|l| l.credit_amount).sum();

        if total_debits != total_credits {
            return Err(AccountingError::ImbalancedJournalEntry {
                debits: total_debits.to_string(),
                credits: total_credits.to_string(),
            });
        }

        let journal_id = Uuid::new_v4();
        let total_amount = total_debits;
        let now = chrono::Utc::now();

        let journal_lines: Vec<JournalEntryLine> = lines
            .into_iter()
            .map(|mut l| {
                l.journal_id = journal_id;
                l
            })
            .collect();

        Ok(JournalEntry {
            journal_id,
            voucher_number,
            entry_date: input.entry_date,
            description: input.description,
            reference: input.reference,
            created_by: input.created_by,
            created_at: now,
            modified_by: None,
            modified_at: None,
            is_reversed: false,
            reversed_by: None,
            status: JournalEntryStatus::Draft,
            lines: journal_lines,
            total_amount,
        })
    }

    fn build_line(
        line_id: Uuid,
        input: CreateJournalEntryLineInput,
        order: u32,
    ) -> JournalEntryLine {
        JournalEntryLine {
            line_id,
            journal_id: Uuid::nil(), // filled in by create()
            account_number: input.account_number,
            account_name: input.account_name,
            debit_amount: input.debit_amount.unwrap_or(Decimal::ZERO),
            credit_amount: input.credit_amount.unwrap_or(Decimal::ZERO),
            description: input.description,
            cost_center: input.cost_center,
            project_code: input.project_code,
            vat_code: input.vat_code,
            vat_amount: input.vat_amount,
            currency: input.currency.unwrap_or_else(|| "SEK".into()),
            exchange_rate: input.exchange_rate,
            line_order: order,
        }
    }

    /// Create a reversal entry for an existing posted journal entry
    pub fn create_reversal(
        original: &JournalEntry,
        reversal_date: NaiveDate,
        reversed_by: String,
        voucher_number: String,
    ) -> AccountingResult<JournalEntry> {
        if original.status != JournalEntryStatus::Posted {
            return Err(AccountingError::InvalidStatusTransition {
                from: original.status.to_string(),
                to: "reversed".into(),
            });
        }

        let reversal_lines: Vec<CreateJournalEntryLineInput> = original
            .lines
            .iter()
            .map(|l| CreateJournalEntryLineInput {
                account_number: l.account_number,
                account_name: l.account_name.clone(),
                debit_amount: Some(l.credit_amount),
                credit_amount: Some(l.debit_amount),
                description: format!("Reversal: {}", l.description),
                cost_center: l.cost_center.clone(),
                project_code: l.project_code.clone(),
                vat_code: l.vat_code.clone(),
                vat_amount: l.vat_amount,
                currency: Some(l.currency.clone()),
                exchange_rate: l.exchange_rate,
            })
            .collect();

        Self::create(
            CreateJournalEntryInput {
                entry_date: reversal_date,
                description: format!("Reversal of {}", original.voucher_number),
                reference: Some(original.journal_id.to_string()),
                created_by: reversed_by,
                lines: reversal_lines,
            },
            voucher_number,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn test_create_journal_entry_balanced_entry_succeeds() {
        let result = JournalEntryService::create(balanced_input(), "V000001".into());
        assert!(result.is_ok());
    }

    #[test]
    fn test_create_journal_entry_empty_lines_returns_invalid_input() {
        let input = CreateJournalEntryInput {
            entry_date: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            description: "Empty".into(),
            reference: None,
            created_by: "test".into(),
            lines: vec![],
        };
        let result = JournalEntryService::create(input, "V000002".into());
        assert!(matches!(result, Err(AccountingError::InvalidInput { .. })));
    }

    #[test]
    fn test_create_journal_entry_imbalanced_returns_error() {
        let mut input = balanced_input();
        input.lines[1].credit_amount = Some(Decimal::new(900, 0));
        let result = JournalEntryService::create(input, "V000003".into());
        assert!(matches!(
            result,
            Err(AccountingError::ImbalancedJournalEntry { .. })
        ));
    }

    #[test]
    fn test_create_journal_entry_sets_draft_status() {
        let entry = JournalEntryService::create(balanced_input(), "V000001".into()).unwrap();
        assert_eq!(entry.status, JournalEntryStatus::Draft);
    }

    #[test]
    fn test_create_journal_entry_assigns_journal_id_to_all_lines() {
        let entry = JournalEntryService::create(balanced_input(), "V000001".into()).unwrap();
        for line in &entry.lines {
            assert_eq!(line.journal_id, entry.journal_id);
        }
    }

    #[test]
    fn test_create_reversal_from_non_posted_returns_error() {
        let entry = JournalEntryService::create(balanced_input(), "V000001".into()).unwrap();
        // entry is Draft, not Posted
        let result = JournalEntryService::create_reversal(
            &entry,
            NaiveDate::from_ymd_opt(2024, 2, 1).unwrap(),
            "admin".into(),
            "V000002".into(),
        );
        assert!(matches!(
            result,
            Err(AccountingError::InvalidStatusTransition { .. })
        ));
    }

    #[test]
    fn test_create_reversal_from_posted_swaps_debits_and_credits() {
        let mut entry = JournalEntryService::create(balanced_input(), "V000001".into()).unwrap();
        entry.status = JournalEntryStatus::Posted;

        let reversal = JournalEntryService::create_reversal(
            &entry,
            NaiveDate::from_ymd_opt(2024, 2, 1).unwrap(),
            "admin".into(),
            "V000002".into(),
        )
        .unwrap();

        // Original line 0: debit=1000, credit=0 → reversal should be debit=0, credit=1000
        assert_eq!(reversal.lines[0].debit_amount, entry.lines[0].credit_amount);
        assert_eq!(reversal.lines[0].credit_amount, entry.lines[0].debit_amount);
    }
}
