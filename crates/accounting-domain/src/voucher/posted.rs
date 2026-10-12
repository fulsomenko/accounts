use super::draft::DraftVoucher;
use super::error::VoucherError;
use super::line::VoucherLine;
use super::number::VoucherNumber;
use super::record::PostedVoucherRecord;
use crate::clock::Clock;
use crate::ids::VoucherId;
use crate::money::Amount;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

/// A registered verifikation. It has no public fields and no `&mut self` methods.
///
/// ```compile_fail
/// fn tamper(v: &mut accounting_domain::voucher::PostedVoucher) {
///     v.description = String::from("changed");
/// }
/// ```
///
/// ```
/// fn read(v: &accounting_domain::voucher::PostedVoucher) -> &str {
///     v.description()
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "PostedVoucherRecord", into = "PostedVoucherRecord")]
pub struct PostedVoucher {
    pub(super) id: VoucherId,
    pub(super) number: VoucherNumber,
    pub(super) date: NaiveDate,
    pub(super) registered_at: DateTime<Utc>,
    pub(super) description: String,
    pub(super) lines: Vec<VoucherLine>,
    pub(super) underlag: Vec<String>,
    pub(super) storno_of: Option<VoucherId>,
    pub(super) stornoed_by: Option<VoucherId>,
    pub(super) posted_by: String,
}

impl PostedVoucher {
    pub(crate) fn from_parts(
        draft: DraftVoucher,
        number: VoucherNumber,
        registered_at: DateTime<Utc>,
        posted_by: &str,
    ) -> Self {
        Self {
            id: draft.id,
            number,
            date: draft.date,
            registered_at,
            description: draft.description,
            lines: draft.lines,
            underlag: draft.underlag,
            storno_of: draft.storno_of,
            stornoed_by: None,
            posted_by: posted_by.to_string(),
        }
    }

    pub fn id(&self) -> VoucherId {
        self.id
    }

    pub fn number(&self) -> &VoucherNumber {
        &self.number
    }

    pub fn date(&self) -> NaiveDate {
        self.date
    }

    pub fn registered_at(&self) -> DateTime<Utc> {
        self.registered_at
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn lines(&self) -> &[VoucherLine] {
        &self.lines
    }

    pub fn underlag(&self) -> &[String] {
        &self.underlag
    }

    pub fn storno_of(&self) -> Option<VoucherId> {
        self.storno_of
    }

    pub fn stornoed_by(&self) -> Option<VoucherId> {
        self.stornoed_by
    }

    pub fn posted_by(&self) -> &str {
        &self.posted_by
    }

    /// Sum of all debit amounts.
    pub fn total(&self) -> Amount {
        self.lines.iter().map(|l| l.debit).sum()
    }

    /// Builds the correcting draft: every line mirrored, same series, storno_of = self.id.
    pub fn storno(
        &self,
        id: VoucherId,
        date: NaiveDate,
        clock: &dyn Clock,
    ) -> Result<DraftVoucher, VoucherError> {
        if self.storno_of.is_some() {
            return Err(VoucherError::StornoOfStorno { original: self.id });
        }
        if let Some(by) = self.stornoed_by {
            return Err(VoucherError::AlreadyStornoed {
                original: self.id,
                by,
            });
        }
        if date < self.date {
            return Err(VoucherError::StornoBeforeOriginal {
                date,
                original_date: self.date,
            });
        }
        let text = format!("Storno av {}: {}", self.number, self.description);
        let mut draft = DraftVoucher::new(id, self.number.series.clone(), date, &text, clock);
        draft.lines = self.lines.iter().map(VoucherLine::mirrored).collect();
        draft.storno_of = Some(self.id);
        Ok(draft)
    }

    /// The one permitted change after posting; consumes self so no `&mut self` API exists.
    pub fn with_stornoed_by(self, storno: &PostedVoucher) -> Result<PostedVoucher, VoucherError> {
        if storno.storno_of != Some(self.id) {
            return Err(VoucherError::StornoBackPointerMismatch {
                original: self.id,
                storno: storno.id,
            });
        }
        if let Some(by) = self.stornoed_by {
            return Err(VoucherError::AlreadyStornoed {
                original: self.id,
                by,
            });
        }
        Ok(PostedVoucher {
            stornoed_by: Some(storno.id),
            ..self
        })
    }
}
