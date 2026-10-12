mod reports;

pub use reports::MomsResponse;

use accounting_api::{AccountDto, FiscalYearDto, PostedVoucherDto};
use serde::Serialize;

/// One chart account with its balance as of the requested date.
#[derive(Debug, Serialize)]
pub struct AccountBalanceResponse {
    pub account: AccountDto,
    pub balance: String,
}

/// Id of a removed draft.
#[derive(Debug, Serialize)]
pub struct DeletedResponse {
    pub deleted: String,
}

/// One file a tool wrote.
#[derive(Debug, Serialize)]
pub struct WrittenFile {
    pub path: String,
    pub bytes: u64,
}

/// Files a tool wrote, in write order.
#[derive(Debug, Serialize)]
pub struct WrittenFilesResponse {
    pub files: Vec<WrittenFile>,
}

/// A rendered document, written to disk and returned inline.
#[derive(Debug, Serialize)]
pub struct RenderedDocumentResponse {
    pub path: String,
    pub bytes: u64,
    pub markdown: String,
}

/// Outcome of closing a fiscal year.
#[derive(Debug, Serialize)]
pub struct CloseYearResponse {
    pub fiscal_year: FiscalYearDto,
    pub vouchers: Vec<PostedVoucherDto>,
    pub result_before_tax: String,
    pub tax: String,
    pub net_result: String,
}
