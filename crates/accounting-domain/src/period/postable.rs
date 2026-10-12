use super::fiscal_year::{year_containing, FiscalYear};
use crate::settings::CompanySettings;
use accounting_core::AccountingError;
use chrono::NaiveDate;

/// Why a voucher cannot be dated on a given day.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum NotPostable {
    #[error("no fiscal year contains {date}")]
    NoFiscalYear { date: NaiveDate },
    #[error("{date} is in the closed fiscal year {start}..={end}")]
    YearClosed {
        date: NaiveDate,
        start: NaiveDate,
        end: NaiveDate,
    },
    #[error("{date} is on or before the period lock {locked_through}")]
    PeriodLocked {
        date: NaiveDate,
        locked_through: NaiveDate,
    },
}

/// The open fiscal year a voucher dated `date` belongs to.
pub fn postable_year<'a>(
    date: NaiveDate,
    years: &'a [FiscalYear],
    settings: &CompanySettings,
) -> Result<&'a FiscalYear, NotPostable> {
    let year = year_containing(date, years).ok_or(NotPostable::NoFiscalYear { date })?;
    if !year.is_open() {
        return Err(NotPostable::YearClosed {
            date,
            start: year.start(),
            end: year.end(),
        });
    }
    match settings.locked_through() {
        Some(locked_through) if date <= locked_through => Err(NotPostable::PeriodLocked {
            date,
            locked_through,
        }),
        _ => Ok(year),
    }
}

/// True when a voucher may be dated `date`.
pub fn date_is_postable(date: NaiveDate, years: &[FiscalYear], settings: &CompanySettings) -> bool {
    postable_year(date, years, settings).is_ok()
}

impl From<NotPostable> for AccountingError {
    fn from(e: NotPostable) -> Self {
        match e {
            NotPostable::NoFiscalYear { .. } => AccountingError::InvalidInput {
                message: e.to_string(),
            },
            _ => AccountingError::PeriodLocked {
                period: e.to_string(),
            },
        }
    }
}

#[cfg(test)]
#[path = "postable_tests.rs"]
mod tests;
