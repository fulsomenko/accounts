use thiserror::Error;

#[derive(Error, Debug, Clone)]
pub enum AccountingError {
    // --- Domain errors ---
    #[error("Account not found: {account_number}")]
    AccountNotFound { account_number: u32 },

    #[error("Journal entry not found: {journal_id}")]
    JournalEntryNotFound { journal_id: String },

    #[error("Ledger transaction not found: {transaction_id}")]
    LedgerTransactionNotFound { transaction_id: String },

    #[error("Fiscal year not found: {year}")]
    FiscalYearNotFound { year: i32 },

    #[error("Period is locked: {period}")]
    PeriodLocked { period: String },

    #[error("Journal entry is not balanced: debits={debits}, credits={credits}")]
    ImbalancedJournalEntry { debits: String, credits: String },

    #[error("Journal entry status transition invalid: {from} -> {to}")]
    InvalidStatusTransition { from: String, to: String },

    #[error("Account number out of range: {account_number}")]
    InvalidAccountNumber { account_number: u32 },

    #[error("Duplicate voucher number: {voucher_number}")]
    DuplicateVoucherNumber { voucher_number: String },

    #[error("Account already exists: {account_number}")]
    AccountAlreadyExists { account_number: u32 },

    #[error("Invalid VAT rate: {rate}")]
    InvalidVatRate { rate: String },

    #[error("Invalid amount: {amount}")]
    InvalidAmount { amount: String },

    #[error("SIE format error: {message}")]
    SieFormatError { message: String },

    #[error("SIE validation error: {message}")]
    SieValidationError { message: String },

    #[error("Fiscal year already closed: {year}")]
    FiscalYearAlreadyClosed { year: i32 },

    // --- Persistence errors ---
    #[error("Persistence error: {0}")]
    PersistenceError(String),

    #[error("Serialization error: {0}")]
    SerializationError(String),

    #[error("{entity} not found: {id}")]
    NotFound { entity: String, id: String },

    #[error("Storage conflict: {message}")]
    StorageConflict { message: String },

    #[error("Storage unavailable: {reason}")]
    StorageUnavailable { reason: String },

    #[error("Storage corrupt: {0}")]
    StorageCorrupt(String),

    #[error("Operation not supported by this backend: {operation}")]
    StorageUnsupported { operation: String },

    // --- General ---
    #[error("Invalid input: {message}")]
    InvalidInput { message: String },

    #[error("Internal error: {message}")]
    Internal { message: String },
}

pub type AccountingResult<T> = Result<T, AccountingError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_account_not_found_displays_account_number() {
        let err = AccountingError::AccountNotFound {
            account_number: 1930,
        };
        assert_eq!(err.to_string(), "Account not found: 1930");
    }

    #[test]
    fn test_imbalanced_journal_entry_displays_both_sides() {
        let err = AccountingError::ImbalancedJournalEntry {
            debits: "1000".into(),
            credits: "900".into(),
        };
        let msg = err.to_string();
        assert!(msg.contains("1000"), "should contain debit amount");
        assert!(msg.contains("900"), "should contain credit amount");
    }

    #[test]
    fn test_accounting_error_is_cloneable() {
        let err = AccountingError::AccountNotFound {
            account_number: 1000,
        };
        let cloned = err.clone();
        assert_eq!(err.to_string(), cloned.to_string());
    }

    #[test]
    fn test_invalid_input_message_preserved() {
        let msg = "amount must be positive";
        let err = AccountingError::InvalidInput {
            message: msg.into(),
        };
        assert!(err.to_string().contains(msg));
    }

    #[test]
    fn test_storage_unavailable_displays_reason() {
        let err = AccountingError::StorageUnavailable {
            reason: "disk gone".into(),
        };
        assert_eq!(err.to_string(), "Storage unavailable: disk gone");
    }

    #[test]
    fn test_not_found_displays_entity_and_id() {
        let err = AccountingError::NotFound {
            entity: "voucher".into(),
            id: "42".into(),
        };
        assert_eq!(err.to_string(), "voucher not found: 42");
    }
}
