use crate::account_number::AccountNumber;
use crate::codes::SeriesCode;
use crate::ids::{FiscalYearId, VoucherId};
use crate::money::Amount;
use crate::period::NotPostable;
use accounting_core::AccountingError;
use chrono::NaiveDate;

/// Why a voucher cannot be posted, stornoed or rehydrated. Line indexes are 0-based.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum VoucherError {
    #[error("a voucher needs at least 2 lines, got {count}")]
    TooFewLines { count: usize },
    #[error("voucher does not balance: debit {debit}, credit {credit}")]
    Unbalanced { debit: Amount, credit: Amount },
    #[error("line {line} has both a debit and a credit amount")]
    BothSides { line: usize },
    #[error("line {line} has a negative amount")]
    NegativeAmount { line: usize },
    #[error("line {line} has neither a debit nor a credit amount")]
    ZeroLine { line: usize },
    #[error("line {line}: account {account} does not exist")]
    UnknownAccount { line: usize, account: AccountNumber },
    #[error("line {line}: account {account} is inactive")]
    InactiveAccount { line: usize, account: AccountNumber },
    #[error("voucher description is empty")]
    EmptyDescription,
    #[error("posted_by is empty")]
    EmptyPostedBy,
    #[error(transparent)]
    DateNotPostable(#[from] NotPostable),
    #[error("voucher number series {got} does not match draft series {expected}")]
    SeriesMismatch {
        expected: SeriesCode,
        got: SeriesCode,
    },
    #[error(
        "voucher number year {got} does not match the fiscal year {expected} containing the date"
    )]
    YearMismatch {
        expected: FiscalYearId,
        got: FiscalYearId,
    },
    #[error("voucher sequence numbers start at 1")]
    ZeroSequence,
    #[error("voucher {original} is itself a storno and cannot be stornoed")]
    StornoOfStorno { original: VoucherId },
    #[error("voucher {original} was already stornoed by {by}")]
    AlreadyStornoed { original: VoucherId, by: VoucherId },
    #[error("storno date {date} is before the original voucher date {original_date}")]
    StornoBeforeOriginal {
        date: NaiveDate,
        original_date: NaiveDate,
    },
    #[error("storno draft refers to {expected:?} but the supplied original is {got:?}")]
    StornoOriginalMismatch {
        expected: Option<VoucherId>,
        got: Option<VoucherId>,
    },
    #[error("storno lines do not mirror the original voucher")]
    StornoLinesNotMirrored,
    #[error("voucher {storno} is not a storno of {original}")]
    StornoBackPointerMismatch {
        original: VoucherId,
        storno: VoucherId,
    },
    #[error("storno draft {id} refers to itself")]
    DraftStornoOfItself { id: VoucherId },
}

impl From<VoucherError> for AccountingError {
    fn from(e: VoucherError) -> Self {
        AccountingError::InvalidInput {
            message: e.to_string(),
        }
    }
}
