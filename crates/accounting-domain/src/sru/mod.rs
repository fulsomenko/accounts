mod ink2r;
mod ink2s;
mod latin1;
mod period;
mod ranges;
mod table;
mod values;
mod writer;

#[cfg(test)]
mod tests;

use crate::account_number::AccountNumber;
use accounting_core::AccountingError;

pub use ink2r::ink2r_values;
pub use ink2s::{ink2_values, ink2s_values, Ink2sAdjustments, Ink2sAnswers};
pub use latin1::{check_string_value, encode_line};
pub use period::BlankettPeriod;
pub use ranges::{account_to_sru, RangeKind, RangeTable};
pub use table::{FieldRule, FieldSign, FieldSpec, FieldTable, SruDatatype};
pub use values::{FieldValue, FieldValues};
pub use writer::{write_blanketter, write_info, Blankett, BlankettKind, InfoSru, SruSender};

/// Failures while building or writing SRU files.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum SruError {
    #[error("field table line {line}: {message}")]
    Table { line: usize, message: String },
    #[error("account {account} has a non-zero balance but no SRU code")]
    MissingSruCode { account: AccountNumber },
    #[error("account {account} has SRU code {code} which is not a field of {blankett}")]
    UnknownSruCode {
        account: AccountNumber,
        code: u16,
        blankett: &'static str,
    },
    #[error("field {code} must not be negative (got {value})")]
    NegativeNotAllowed { code: u16, value: i64 },
    #[error("field {code} is not an input field of INK2S")]
    NotAnInputField { code: u16 },
    #[error("character {0:?} cannot be encoded in ISO-8859-1")]
    Unencodable(char),
    #[error("'#' is not allowed inside a string value: {0}")]
    HashInString(String),
    #[error("postnummer must be five digits: {0}")]
    InvalidPostnummer(String),
    #[error("field {code} is not supported as an INK2S input in v1")]
    UnsupportedInput { code: u16 },
    #[error("amount of field {code} exceeds the whole-kronor range")]
    AmountOutOfRange { code: u16 },
}

impl From<SruError> for AccountingError {
    fn from(e: SruError) -> Self {
        AccountingError::InvalidInput {
            message: e.to_string(),
        }
    }
}
