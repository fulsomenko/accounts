mod balances;
mod balans;
mod grundbok;
mod huvudbok;
mod resultat;
mod saldobalans;
mod view;

#[cfg(test)]
mod tests;

pub use balances::Balances;
pub use balans::BalansRakning;
pub use huvudbok::{Huvudbok, HuvudbokRow};
pub use resultat::{ResultatRakning, RrBlock, RrSection};
pub use saldobalans::{Saldobalans, SaldobalansRow};
pub use view::LedgerView;

use crate::account_number::{AccountClass, AccountNumber};
use crate::money::Amount;
use crate::period::FiscalYear;
use accounting_core::AccountingError;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Inclusive date range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DateRange {
    pub start: NaiveDate,
    pub end: NaiveDate,
}

impl DateRange {
    pub fn new(start: NaiveDate, end: NaiveDate) -> Result<Self, ReportError> {
        if end < start {
            return Err(ReportError::EmptyRange { start, end });
        }
        Ok(Self { start, end })
    }

    pub fn of_year(year: &FiscalYear) -> Self {
        Self {
            start: year.start(),
            end: year.end(),
        }
    }

    pub fn contains(&self, date: NaiveDate) -> bool {
        self.start <= date && date <= self.end
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatementLine {
    pub account: AccountNumber,
    pub name: String,
    pub amount: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ReportError {
    #[error("no fiscal year contains {date}")]
    NoFiscalYear { date: NaiveDate },
    #[error("date range {start}..={end} is empty")]
    EmptyRange { start: NaiveDate, end: NaiveDate },
    #[error("date range {start}..={end} spans more than one fiscal year")]
    RangeSpansYears { start: NaiveDate, end: NaiveDate },
    #[error("account {account} is not in the chart")]
    UnknownAccount { account: AccountNumber },
}

impl From<ReportError> for AccountingError {
    fn from(err: ReportError) -> Self {
        AccountingError::InvalidInput {
            message: err.to_string(),
        }
    }
}

/// Statement presentation sign: assets as stored, every other class credit-normal positive.
pub fn presented(account: AccountNumber, internal: Amount) -> Amount {
    if account.class() == AccountClass::Asset {
        internal
    } else {
        -internal
    }
}
