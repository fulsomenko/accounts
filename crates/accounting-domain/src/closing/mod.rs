mod generate;
mod preconditions;

#[cfg(test)]
mod tests;

use crate::account_number::AccountNumber;
use crate::ids::FiscalYearId;
use crate::money::Amount;
use crate::period::NotPostable;
use accounting_core::AccountingError;
use chrono::NaiveDate;
use std::ops::RangeInclusive;

pub use generate::closing_vouchers;
pub use preconditions::year_close_preconditions;

pub const ARETS_RESULTAT_RR: u16 = 8999;
pub const ARETS_RESULTAT_BR: u16 = 2099;
pub const SKATT_PA_ARETS_RESULTAT: u16 = 8910;
pub const SKATTESKULD: u16 = 2510;
/// Class Result: the booking of the result, never part of the result itself.
pub const RESULT_BOOKING_RANGE: RangeInclusive<u16> = 8990..=8999;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ClosingError {
    #[error("fiscal year {year} is not open")]
    YearNotOpen { year: FiscalYearId },
    #[error("an earlier fiscal year {year} is still open; close it first")]
    EarlierYearOpen { year: FiscalYearId },
    #[error("{count} draft(s) are dated in the year; post or delete them first")]
    DraftsInYear { count: usize },
    #[error("account {account} already carries a booked result in this year")]
    ResultAlreadyBooked { account: AccountNumber },
    #[error("the year end is not postable: {source}")]
    YearEndNotPostable {
        #[source]
        source: NotPostable,
    },
    #[error("balances are as of {as_of} for year {year}, expected the year end {year_end}")]
    BalancesNotAtYearEnd {
        as_of: NaiveDate,
        year: FiscalYearId,
        year_end: NaiveDate,
    },
    #[error("tax amount {tax} is negative")]
    NegativeTax { tax: Amount },
    #[error("closing account {number} is missing or inactive in the chart")]
    ClosingAccountMissing { number: u16 },
}

impl From<ClosingError> for AccountingError {
    fn from(err: ClosingError) -> Self {
        AccountingError::InvalidInput {
            message: err.to_string(),
        }
    }
}

pub(crate) fn closing_account(number: u16) -> Result<AccountNumber, ClosingError> {
    AccountNumber::new(number).map_err(|_| ClosingError::ClosingAccountMissing { number })
}
