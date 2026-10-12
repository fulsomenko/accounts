use super::draft::DraftVoucher;
use super::error::VoucherError;
use super::line::VoucherLine;
use super::number::VoucherNumber;
use super::posted::PostedVoucher;
use super::validate::check_structure;
use crate::codes::SeriesCode;
use crate::ids::VoucherId;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

/// Flat, all-pub persistence shape. Converting to `PostedVoucher` re-runs the structural rules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostedVoucherRecord {
    pub id: VoucherId,
    pub number: VoucherNumber,
    pub date: NaiveDate,
    pub registered_at: DateTime<Utc>,
    pub description: String,
    pub lines: Vec<VoucherLine>,
    pub underlag: Vec<String>,
    pub storno_of: Option<VoucherId>,
    pub stornoed_by: Option<VoucherId>,
    pub posted_by: String,
}

/// Flat, all-pub persistence shape for drafts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftVoucherRecord {
    pub id: VoucherId,
    pub series: SeriesCode,
    pub date: NaiveDate,
    pub description: String,
    pub lines: Vec<VoucherLine>,
    pub underlag: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub storno_of: Option<VoucherId>,
}

impl TryFrom<PostedVoucherRecord> for PostedVoucher {
    type Error = VoucherError;

    fn try_from(r: PostedVoucherRecord) -> Result<Self, VoucherError> {
        check_structure(&r.description, &r.lines)?;
        if r.number.seq == 0 {
            return Err(VoucherError::ZeroSequence);
        }
        if r.posted_by.trim().is_empty() {
            return Err(VoucherError::EmptyPostedBy);
        }
        Ok(PostedVoucher {
            id: r.id,
            number: r.number,
            date: r.date,
            registered_at: r.registered_at,
            description: r.description,
            lines: r.lines,
            underlag: r.underlag,
            storno_of: r.storno_of,
            stornoed_by: r.stornoed_by,
            posted_by: r.posted_by,
        })
    }
}

impl From<PostedVoucher> for PostedVoucherRecord {
    fn from(v: PostedVoucher) -> Self {
        Self {
            id: v.id,
            number: v.number,
            date: v.date,
            registered_at: v.registered_at,
            description: v.description,
            lines: v.lines,
            underlag: v.underlag,
            storno_of: v.storno_of,
            stornoed_by: v.stornoed_by,
            posted_by: v.posted_by,
        }
    }
}

impl TryFrom<DraftVoucherRecord> for DraftVoucher {
    type Error = VoucherError;

    /// Rejects only `storno_of == Some(id)`; drafts may be unbalanced or incomplete.
    fn try_from(r: DraftVoucherRecord) -> Result<Self, VoucherError> {
        if r.storno_of == Some(r.id) {
            return Err(VoucherError::DraftStornoOfItself { id: r.id });
        }
        Ok(DraftVoucher {
            id: r.id,
            series: r.series,
            date: r.date,
            description: r.description,
            lines: r.lines,
            underlag: r.underlag,
            created_at: r.created_at,
            storno_of: r.storno_of,
        })
    }
}

impl From<DraftVoucher> for DraftVoucherRecord {
    fn from(d: DraftVoucher) -> Self {
        Self {
            id: d.id,
            series: d.series,
            date: d.date,
            description: d.description,
            lines: d.lines,
            underlag: d.underlag,
            created_at: d.created_at,
            storno_of: d.storno_of,
        }
    }
}
