//! Pure generators for accrual reversal pairs and straight-line depreciation schedules.

mod accrual;
mod depreciation;

pub use accrual::{accrual_pair, AccrualSpec};
pub use depreciation::{depreciation_schedule, DepreciationSpec};

use crate::clock::Clock;
use crate::codes::SeriesCode;
use crate::id_gen::IdGen;
use accounting_core::AccountingError;

/// What every generated draft needs from the caller besides its content.
#[derive(Clone, Copy)]
pub struct DraftMeta<'a> {
    pub series: &'a SeriesCode,
    pub ids: &'a dyn IdGen,
    pub clock: &'a dyn Clock,
}

fn invalid(message: String) -> AccountingError {
    AccountingError::InvalidInput { message }
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::DraftMeta;
    use crate::clock::FixedClock;
    use crate::codes::SeriesCode;
    use crate::id_gen::SequentialIdGen;
    use crate::{AccountNumber, Amount};
    use chrono::{NaiveDate, TimeZone, Utc};

    pub fn acct(n: u16) -> AccountNumber {
        AccountNumber::new(n).unwrap()
    }

    pub fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    pub fn kr(ore: i64) -> Amount {
        Amount::from_ore(ore)
    }

    pub fn with_meta<T>(f: impl FnOnce(DraftMeta<'_>) -> T) -> T {
        let series = SeriesCode::new("A").unwrap();
        let ids = SequentialIdGen::new();
        let clock = FixedClock::new(Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap());
        f(DraftMeta {
            series: &series,
            ids: &ids,
            clock: &clock,
        })
    }
}
