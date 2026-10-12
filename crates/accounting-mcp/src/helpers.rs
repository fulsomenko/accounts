use crate::error::McpToolError;
use accounting_domain::{AccountNumber, Amount, FiscalYearId, SeriesCode, VatCode, VoucherId};
use chrono::{DateTime, Days, NaiveDate, NaiveTime, TimeDelta, Utc};
use rmcp::model::{CallToolResult, Content, ErrorData as McpError};
use std::path::PathBuf;

type UtcRange = (Option<DateTime<Utc>>, Option<DateTime<Utc>>);

pub(crate) fn ok_json<T: serde::Serialize>(value: &T) -> Result<CallToolResult, McpError> {
    let json = serde_json::to_string_pretty(value)
        .map_err(|e| McpError::internal_error(format!("Serialization error: {}", e), None))?;
    Ok(CallToolResult::success(vec![Content::text(json)]))
}

pub(crate) fn invalid(field: &'static str, message: String) -> McpError {
    McpToolError::InvalidArgument { field, message }.into()
}

pub(crate) fn parse_date(field: &'static str, s: &str) -> Result<NaiveDate, McpError> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .map_err(|_| invalid(field, format!("invalid date '{s}', use YYYY-MM-DD")))
}

pub(crate) fn parse_amount(field: &'static str, s: &str) -> Result<Amount, McpError> {
    s.parse::<Amount>()
        .map_err(|_| invalid(field, format!("invalid amount '{s}', use e.g. 1250.00")))
}

pub(crate) fn parse_account(field: &'static str, n: u32) -> Result<AccountNumber, McpError> {
    u16::try_from(n)
        .ok()
        .and_then(|n| AccountNumber::new(n).ok())
        .ok_or_else(|| invalid(field, format!("account number out of range: {n}")))
}

pub(crate) fn parse_voucher_id(field: &'static str, s: &str) -> Result<VoucherId, McpError> {
    s.parse()
        .map_err(|_| invalid(field, format!("invalid UUID '{s}'")))
}

pub(crate) fn parse_fiscal_year_id(field: &'static str, s: &str) -> Result<FiscalYearId, McpError> {
    s.parse()
        .map_err(|_| invalid(field, format!("invalid UUID '{s}'")))
}

pub(crate) fn parse_vat_code(field: &'static str, s: &str) -> Result<VatCode, McpError> {
    s.parse()
        .map_err(|e| invalid(field, format!("invalid VAT code '{s}': {e}")))
}

pub(crate) fn parse_series(field: &'static str, s: &str) -> Result<SeriesCode, McpError> {
    SeriesCode::new(&s.to_uppercase())
        .map_err(|e| invalid(field, format!("invalid series '{s}': {e}")))
}

fn start_of_day(date: NaiveDate) -> DateTime<Utc> {
    date.and_time(NaiveTime::MIN).and_utc()
}

fn end_of_day(field: &'static str, date: NaiveDate) -> Result<DateTime<Utc>, McpError> {
    let next = date
        .checked_add_days(Days::new(1))
        .ok_or_else(|| invalid(field, format!("{date} is out of range")))?;
    Ok(start_of_day(next) - TimeDelta::microseconds(1))
}

/// Day bounds as UTC instants for `AuditFilter`: `from` at 00:00, `to` through 23:59:59.999999.
pub(crate) fn parse_utc_day_range(
    from: Option<&str>,
    to: Option<&str>,
) -> Result<UtcRange, McpError> {
    let from = from.map(|s| parse_date("from", s)).transpose()?;
    let to = to.map(|s| parse_date("to", s)).transpose()?;
    Ok((
        from.map(start_of_day),
        to.map(|d| end_of_day("to", d)).transpose()?,
    ))
}

pub(crate) fn require_absolute(field: &'static str, path: &str) -> Result<PathBuf, McpError> {
    let path = PathBuf::from(path);
    if path.is_absolute() {
        Ok(path)
    } else {
        Err(invalid(
            field,
            format!("'{}' is not an absolute path", path.display()),
        ))
    }
}
