use accounting_api::{AccountDto, DraftVoucherDto, FiscalYearDto, PostedVoucherDto};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct AccountRow {
    pub account: AccountDto,
    pub balance: String,
}

#[derive(Debug, Serialize)]
pub struct VoucherList {
    pub drafts: Vec<DraftVoucherDto>,
    pub posted: Vec<PostedVoucherDto>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", content = "voucher", rename_all = "snake_case")]
pub enum VoucherResponse {
    Draft(DraftVoucherDto),
    Posted(PostedVoucherDto),
}

#[derive(Debug, Serialize)]
pub struct DeletedResponse {
    pub deleted: String,
}

#[derive(Debug, Serialize)]
pub struct YearCloseResponse {
    pub fiscal_year: FiscalYearDto,
    pub vouchers: Vec<PostedVoucherDto>,
    pub result_before_tax: String,
    pub tax: String,
    pub net_result: String,
}

#[derive(Debug, Serialize)]
pub struct WrittenFile {
    pub path: String,
    pub bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct WrittenFiles {
    pub files: Vec<WrittenFile>,
}
