use super::error::VoucherError;
use super::line::VoucherLine;
use super::number::VoucherNumber;
use super::posted::PostedVoucher;
use super::record::DraftVoucherRecord;
use super::validate::{check_accounts, check_storno, check_structure, PostingCheck};
use crate::clock::Clock;
use crate::codes::SeriesCode;
use crate::ids::{FiscalYearId, VoucherId};
use crate::period::postable_year;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

/// An editable verifikation that has not been registered yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "DraftVoucherRecord", into = "DraftVoucherRecord")]
pub struct DraftVoucher {
    pub id: VoucherId,
    pub series: SeriesCode,
    pub date: NaiveDate,
    pub description: String,
    pub lines: Vec<VoucherLine>,
    pub underlag: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub(super) storno_of: Option<VoucherId>,
}

impl DraftVoucher {
    pub fn new(
        id: VoucherId,
        series: SeriesCode,
        date: NaiveDate,
        description: &str,
        clock: &dyn Clock,
    ) -> Self {
        Self {
            id,
            series,
            date,
            description: description.to_string(),
            lines: Vec::new(),
            underlag: Vec::new(),
            created_at: clock.now(),
            storno_of: None,
        }
    }

    pub fn storno_of(&self) -> Option<VoucherId> {
        self.storno_of
    }

    /// Structural rules only; used by forms for live feedback.
    pub fn check_structure(&self) -> Result<(), VoucherError> {
        check_structure(&self.description, &self.lines)
    }

    /// Full validation. Returns the id of the fiscal year the voucher belongs to,
    /// so the adapter knows which (year, series) counter to advance before it allocates.
    pub fn validate(&self, check: &PostingCheck<'_>) -> Result<FiscalYearId, VoucherError> {
        self.check_structure()?;
        check_accounts(&self.lines, check.accounts)?;
        let year = postable_year(self.date, check.years, check.settings)?.id();
        check_storno(self, check.storno_original)?;
        Ok(year)
    }

    /// Re-validates and converts. The only way to obtain a PostedVoucher besides
    /// deserialising a stored record.
    pub fn post(
        self,
        number: VoucherNumber,
        check: &PostingCheck<'_>,
        clock: &dyn Clock,
        posted_by: &str,
    ) -> Result<PostedVoucher, VoucherError> {
        let year = self.validate(check)?;
        if number.seq == 0 {
            return Err(VoucherError::ZeroSequence);
        }
        if number.series != self.series {
            return Err(VoucherError::SeriesMismatch {
                expected: self.series.clone(),
                got: number.series,
            });
        }
        if number.year != year {
            return Err(VoucherError::YearMismatch {
                expected: year,
                got: number.year,
            });
        }
        if posted_by.trim().is_empty() {
            return Err(VoucherError::EmptyPostedBy);
        }
        Ok(PostedVoucher::from_parts(
            self,
            number,
            clock.now(),
            posted_by,
        ))
    }
}
