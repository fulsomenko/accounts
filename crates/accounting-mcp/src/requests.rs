use rmcp::schemars;
use serde::Deserialize;

/// Tool input for `GetAccountBalanceRequest`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetAccountBalanceRequest {
    #[schemars(description = "BAS account number (e.g. 1930 for bank account)")]
    pub account_number: u32,
}

/// Tool input for `GetJournalEntryRequest`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetJournalEntryRequest {
    #[schemars(description = "Journal entry UUID")]
    pub journal_id: String,
}

/// Tool input for `PostJournalEntryRequest`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PostJournalEntryRequest {
    #[schemars(description = "Journal entry UUID to post")]
    pub journal_id: String,
}

/// Tool input for `DateRangeRequest`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct DateRangeRequest {
    #[schemars(description = "Period start date (YYYY-MM-DD)")]
    pub start: String,
    #[schemars(description = "Period end date (YYYY-MM-DD)")]
    pub end: String,
}

/// Tool input for `MomsReportRequest`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct MomsReportRequest {
    #[schemars(
        description = "VAT period: YYYY-MM for monthly filers, YYYY-Qn for quarterly, YYYY for yearly (the fiscal year ending in YYYY)"
    )]
    pub period: String,
}

/// Tool input for `BalanceSheetRequest`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct BalanceSheetRequest {
    #[schemars(description = "As-of date (YYYY-MM-DD)")]
    pub date: String,
}

/// Tool input for `CreateAccountRequest`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateAccountRequest {
    #[schemars(description = "BAS account number (1000–9999)")]
    pub account_number: u32,
    #[schemars(description = "Account name")]
    pub name: String,
    #[schemars(description = "Deprecated: class is derived from the BAS number")]
    pub account_type: Option<String>,
}

/// Tool input for `JournalLineRequest`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct JournalLineRequest {
    #[schemars(description = "BAS account number")]
    pub account_number: u32,
    #[schemars(description = "Debit amount as string (omit or null for credit lines)")]
    pub debit_amount: Option<String>,
    #[schemars(description = "Credit amount as string (omit or null for debit lines)")]
    pub credit_amount: Option<String>,
    #[schemars(description = "Line description")]
    pub description: String,
}

/// Tool input for `CreateJournalEntryRequest`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateJournalEntryRequest {
    #[schemars(description = "Entry date (YYYY-MM-DD)")]
    pub date: String,
    #[schemars(description = "Narration / description of the transaction")]
    pub description: String,
    #[schemars(description = "Who is creating this entry")]
    pub created_by: String,
    #[schemars(description = "Optional reference (invoice number, etc.)")]
    pub reference: Option<String>,
    #[schemars(description = "Journal entry lines (must balance: total debits = total credits)")]
    pub lines: Vec<JournalLineRequest>,
    #[schemars(description = "Post immediately after creating (default: true)")]
    pub post: Option<bool>,
}

/// Tool input for `AccountTransactionsRequest`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct AccountTransactionsRequest {
    #[schemars(description = "BAS account number")]
    pub account_number: u32,
    #[schemars(description = "Filter start date (YYYY-MM-DD), optional")]
    pub start: Option<String>,
    #[schemars(description = "Filter end date (YYYY-MM-DD), optional")]
    pub end: Option<String>,
}
