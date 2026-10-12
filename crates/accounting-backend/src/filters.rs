use accounting_domain::voucher::PostedVoucher;
use accounting_domain::{AccountNumber, AuditEvent, FiscalYearId, SeriesCode};
use chrono::{DateTime, NaiveDate, Utc};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PostedFilter {
    pub year: Option<FiscalYearId>,
    pub series: Option<SeriesCode>,
    /// Inclusive.
    pub from: Option<NaiveDate>,
    /// Inclusive.
    pub to: Option<NaiveDate>,
    /// Vouchers having at least one line on this account (whole voucher returned).
    pub account: Option<AccountNumber>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AuditFilter {
    /// Inclusive.
    pub from: Option<DateTime<Utc>>,
    /// Inclusive.
    pub to: Option<DateTime<Utc>>,
    /// Most recent N, still returned in ascending order.
    pub limit: Option<usize>,
}

impl PostedFilter {
    pub fn matches(&self, v: &PostedVoucher) -> bool {
        self.year.is_none_or(|y| v.number().year == y)
            && self.series.as_ref().is_none_or(|s| &v.number().series == s)
            && self.from.is_none_or(|f| v.date() >= f)
            && self.to.is_none_or(|t| v.date() <= t)
            && self
                .account
                .is_none_or(|a| v.lines().iter().any(|l| l.account == a))
    }
}

impl AuditFilter {
    /// `limit` is applied by the caller.
    pub fn matches(&self, e: &AuditEvent) -> bool {
        self.from.is_none_or(|f| e.at >= f) && self.to.is_none_or(|t| e.at <= t)
    }
}
