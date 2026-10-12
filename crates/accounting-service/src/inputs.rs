use accounting_domain::settings::VatPeriod;
use accounting_domain::voucher::{DraftVoucher, PostedVoucher, VoucherLine};
use accounting_domain::{AccountNumber, MomsRuta, OrgNumber, SeriesCode, SruCode};
use chrono::NaiveDate;

pub use accounting_backend::{AuditFilter, PostedFilter};

/// Everything `initialize` needs to create a company.
#[derive(Debug, Clone)]
pub struct InitCompany {
    pub name: String,
    pub org_number: OrgNumber,
    /// None = not VAT registered.
    pub vat_period: Option<VatPeriod>,
    pub default_series: SeriesCode,
    pub first_year_start: NaiveDate,
    pub first_year_end: NaiveDate,
}

/// Which accounts `list_accounts` returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AccountFilter {
    #[default]
    Active,
    All,
}

/// A chart account to add.
#[derive(Debug, Clone)]
pub struct NewAccount {
    pub number: AccountNumber,
    pub name: String,
    pub sru_code: Option<SruCode>,
    pub vat_box: Option<MomsRuta>,
}

/// Everything in `CompanySettings` except `locked_through`, which only
/// `lock_through` may move (forward only).
#[derive(Debug, Clone, Default)]
pub struct SettingsUpdate {
    pub name: Option<String>,
    pub org_number: Option<OrgNumber>,
    pub vat_period: Option<Option<VatPeriod>>,
    pub default_series: Option<SeriesCode>,
}

/// Content of a draft voucher to create or replace.
#[derive(Debug, Clone)]
pub struct NewDraft {
    /// None = the settings default series on create, the existing series on update.
    pub series: Option<SeriesCode>,
    pub date: NaiveDate,
    pub description: String,
    pub lines: Vec<VoucherLine>,
    pub underlag: Vec<String>,
}

/// A voucher found by id, whichever state it is in.
#[derive(Debug, Clone)]
pub enum AnyVoucher {
    Draft(DraftVoucher),
    Posted(PostedVoucher),
}
