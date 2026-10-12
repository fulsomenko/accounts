use accounting_domain::{AccountNumber, Amount, VoucherId};
use chrono::NaiveDate;
use rmcp::model::{CallToolResult, Content, ErrorData as McpError};

pub(crate) fn ok_json<T: serde::Serialize>(value: &T) -> Result<CallToolResult, McpError> {
    let json = serde_json::to_string_pretty(value)
        .map_err(|e| McpError::internal_error(format!("Serialization error: {}", e), None))?;
    Ok(CallToolResult::success(vec![Content::text(json)]))
}

pub(crate) fn parse_date(s: &str) -> Result<NaiveDate, McpError> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .map_err(|e| McpError::invalid_params(format!("Invalid date '{}': {}", s, e), None))
}

pub(crate) fn parse_amount(s: &str, field: &str) -> Result<Amount, McpError> {
    s.parse::<Amount>()
        .map_err(|_| McpError::invalid_params(format!("Invalid {} amount: {}", field, s), None))
}

pub(crate) fn parse_account(number: u32) -> Result<AccountNumber, McpError> {
    u16::try_from(number)
        .ok()
        .and_then(|n| AccountNumber::new(n).ok())
        .ok_or_else(|| {
            McpError::invalid_params(format!("Account number out of range: {}", number), None)
        })
}

pub(crate) fn parse_voucher_id(s: &str) -> Result<VoucherId, McpError> {
    s.parse()
        .map_err(|_| McpError::invalid_params(format!("Invalid UUID: {}", s), None))
}
