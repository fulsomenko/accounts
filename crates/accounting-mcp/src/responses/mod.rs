mod reports;

pub use reports::{
    BalansrakningResponse, MomsResponse, ResultatrakningResponse, SaldobalansResponse,
};

use accounting_domain::voucher::{DraftVoucher, PostedVoucher, VoucherLine};
use accounting_domain::{AccountClass, Amount, VatCode};
use accounting_service::AnyVoucher;
use serde::Serialize;

/// One chart account with its current balance.
#[derive(Debug, Serialize)]
pub struct AccountResponse {
    pub account_number: u16,
    pub account_name: String,
    pub account_class: AccountClass,
    pub balance_sek: String,
}

/// Current balance of one account.
#[derive(Debug, Serialize)]
pub struct BalanceResponse {
    pub account_number: u16,
    pub current_balance: String,
}

/// List-row view of a draft or posted voucher.
#[derive(Debug, Serialize)]
pub struct VoucherSummary {
    pub journal_id: String,
    pub voucher_number: Option<String>,
    pub entry_date: String,
    pub description: String,
    pub status: &'static str,
    pub total_amount: String,
}

/// One voucher line.
#[derive(Debug, Serialize)]
pub struct LineResponse {
    pub account_number: u16,
    pub debit_amount: String,
    pub credit_amount: String,
    pub description: Option<String>,
    pub vat_code: Option<VatCode>,
}

/// Full voucher with lines and audit trail fields.
#[derive(Debug, Serialize)]
pub struct VoucherDetail {
    #[serde(flatten)]
    pub summary: VoucherSummary,
    pub underlag: Vec<String>,
    pub posted_by: Option<String>,
    pub storno_of: Option<String>,
    pub stornoed_by: Option<String>,
    pub lines: Vec<LineResponse>,
}

/// Outcome of creating or posting a voucher.
#[derive(Debug, Serialize)]
pub struct CreateResult {
    pub journal_id: String,
    pub voucher_number: Option<String>,
    pub status: &'static str,
}

/// One general-ledger row.
#[derive(Debug, Serialize)]
pub struct HuvudbokRowResponse {
    pub transaction_date: String,
    pub voucher_number: String,
    pub description: String,
    pub debit_amount: String,
    pub credit_amount: String,
    pub running_balance: String,
}

fn posted_status(v: &PostedVoucher) -> &'static str {
    if v.storno_of().is_some() {
        "storno"
    } else if v.stornoed_by().is_some() {
        "stornoed"
    } else {
        "posted"
    }
}

fn total_of(lines: &[VoucherLine]) -> Amount {
    lines.iter().map(|l| l.debit).sum()
}

impl From<&DraftVoucher> for VoucherSummary {
    fn from(d: &DraftVoucher) -> Self {
        Self {
            journal_id: d.id.to_string(),
            voucher_number: None,
            entry_date: d.date.to_string(),
            description: d.description.clone(),
            status: "draft",
            total_amount: total_of(&d.lines).to_string(),
        }
    }
}

impl From<&PostedVoucher> for VoucherSummary {
    fn from(v: &PostedVoucher) -> Self {
        Self {
            journal_id: v.id().to_string(),
            voucher_number: Some(v.number().to_string()),
            entry_date: v.date().to_string(),
            description: v.description().to_string(),
            status: posted_status(v),
            total_amount: v.total().to_string(),
        }
    }
}

impl From<&VoucherLine> for LineResponse {
    fn from(l: &VoucherLine) -> Self {
        Self {
            account_number: l.account.get(),
            debit_amount: l.debit.to_string(),
            credit_amount: l.credit.to_string(),
            description: l.description.clone(),
            vat_code: l.vat_code,
        }
    }
}

impl From<&AnyVoucher> for VoucherDetail {
    fn from(v: &AnyVoucher) -> Self {
        match v {
            AnyVoucher::Draft(d) => Self {
                summary: d.into(),
                underlag: d.underlag.clone(),
                posted_by: None,
                storno_of: d.storno_of().map(|id| id.to_string()),
                stornoed_by: None,
                lines: d.lines.iter().map(Into::into).collect(),
            },
            AnyVoucher::Posted(p) => Self {
                summary: p.into(),
                underlag: p.underlag().to_vec(),
                posted_by: Some(p.posted_by().to_string()),
                storno_of: p.storno_of().map(|id| id.to_string()),
                stornoed_by: p.stornoed_by().map(|id| id.to_string()),
                lines: p.lines().iter().map(Into::into).collect(),
            },
        }
    }
}

impl From<&PostedVoucher> for CreateResult {
    fn from(v: &PostedVoucher) -> Self {
        Self {
            journal_id: v.id().to_string(),
            voucher_number: Some(v.number().to_string()),
            status: posted_status(v),
        }
    }
}

impl From<&DraftVoucher> for CreateResult {
    fn from(d: &DraftVoucher) -> Self {
        Self {
            journal_id: d.id.to_string(),
            voucher_number: None,
            status: "draft",
        }
    }
}
