use crate::ids::FiscalYearId;
use accounting_core::AccountingError;
use chrono::{Datelike, Months, NaiveDate};
use serde::{Deserialize, Serialize};

/// Whether a fiscal year still accepts vouchers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FiscalYearStatus {
    Open,
    Closed,
}

/// A räkenskapsår; only constructible through `create` or `restore`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiscalYear {
    id: FiscalYearId,
    start: NaiveDate,
    end: NaiveDate,
    status: FiscalYearStatus,
}

/// Reasons a fiscal year cannot be created or closed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FiscalYearError {
    #[error("fiscal year must end on the last day of a month, got {end}")]
    EndNotMonthEnd { end: NaiveDate },
    #[error("fiscal year end {end} is before start {start}")]
    EndBeforeStart { start: NaiveDate, end: NaiveDate },
    #[error("first fiscal year spans {months} calendar months, at most 18 allowed")]
    FirstYearTooLong { months: u32 },
    #[error("fiscal year must start on {expected}, the day after the latest year ends")]
    NotContiguous { expected: NaiveDate },
    #[error("fiscal year {start}..={end} is not exactly twelve months")]
    NotTwelveMonths { start: NaiveDate, end: NaiveDate },
    #[error("fiscal year {start}..={end} is already closed")]
    AlreadyClosed { start: NaiveDate, end: NaiveDate },
}

impl FiscalYear {
    /// The only validated constructor. `existing` is every year already stored.
    pub fn create(
        id: FiscalYearId,
        start: NaiveDate,
        end: NaiveDate,
        existing: &[FiscalYear],
    ) -> Result<FiscalYear, FiscalYearError> {
        if !is_month_end(end) {
            return Err(FiscalYearError::EndNotMonthEnd { end });
        }
        if end < start {
            return Err(FiscalYearError::EndBeforeStart { start, end });
        }
        match existing.iter().max_by_key(|y| y.end) {
            None => check_first_year(start, end)?,
            Some(latest) => check_follows(latest, start, end)?,
        }
        Ok(FiscalYear {
            id,
            start,
            end,
            status: FiscalYearStatus::Open,
        })
    }

    /// Storage rehydration only; validation ran at `create`.
    pub fn restore(
        id: FiscalYearId,
        start: NaiveDate,
        end: NaiveDate,
        status: FiscalYearStatus,
    ) -> FiscalYear {
        FiscalYear {
            id,
            start,
            end,
            status,
        }
    }

    pub fn id(&self) -> FiscalYearId {
        self.id
    }

    pub fn start(&self) -> NaiveDate {
        self.start
    }

    pub fn end(&self) -> NaiveDate {
        self.end
    }

    pub fn status(&self) -> FiscalYearStatus {
        self.status
    }

    pub fn is_open(&self) -> bool {
        self.status == FiscalYearStatus::Open
    }

    /// True when `start <= date <= end`.
    pub fn contains(&self, date: NaiveDate) -> bool {
        self.start <= date && date <= self.end
    }

    /// Marks the year closed; closing twice is an error and reopening is unsupported.
    pub fn mark_closed(&mut self) -> Result<(), FiscalYearError> {
        if !self.is_open() {
            return Err(FiscalYearError::AlreadyClosed {
                start: self.start,
                end: self.end,
            });
        }
        self.status = FiscalYearStatus::Closed;
        Ok(())
    }
}

/// The year whose range contains `date`, if any.
pub fn year_containing(date: NaiveDate, years: &[FiscalYear]) -> Option<&FiscalYear> {
    years.iter().find(|y| y.contains(date))
}

fn is_month_end(date: NaiveDate) -> bool {
    date.succ_opt().is_none_or(|next| next.day() == 1)
}

fn calendar_months_touched(start: NaiveDate, end: NaiveDate) -> u32 {
    let months = (end.year() - start.year()) * 12 + end.month() as i32 - start.month() as i32;
    u32::try_from(months).map_or(0, |m| m + 1)
}

fn twelve_months_after(start: NaiveDate) -> Option<NaiveDate> {
    start.checked_add_months(Months::new(12))?.pred_opt()
}

fn check_first_year(start: NaiveDate, end: NaiveDate) -> Result<(), FiscalYearError> {
    let months = calendar_months_touched(start, end);
    if months > 18 {
        return Err(FiscalYearError::FirstYearTooLong { months });
    }
    Ok(())
}

fn check_follows(
    latest: &FiscalYear,
    start: NaiveDate,
    end: NaiveDate,
) -> Result<(), FiscalYearError> {
    if latest.end.succ_opt() != Some(start) {
        let expected = latest.end.succ_opt().unwrap_or(latest.end);
        return Err(FiscalYearError::NotContiguous { expected });
    }
    if twelve_months_after(start) != Some(end) {
        return Err(FiscalYearError::NotTwelveMonths { start, end });
    }
    Ok(())
}

impl From<FiscalYearError> for AccountingError {
    fn from(e: FiscalYearError) -> Self {
        match e {
            FiscalYearError::AlreadyClosed { end, .. } => {
                AccountingError::FiscalYearAlreadyClosed { year: end.year() }
            }
            other => AccountingError::InvalidInput {
                message: other.to_string(),
            },
        }
    }
}

#[cfg(test)]
#[path = "fiscal_year_tests.rs"]
mod tests;
