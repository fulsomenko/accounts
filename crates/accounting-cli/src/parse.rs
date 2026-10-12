use accounting_domain::voucher::VoucherLine;
use accounting_domain::{AccountNumber, Amount, VatCode, VoucherId};
use anyhow::{Context, Result};
use chrono::NaiveDate;

pub(crate) fn parse_date(s: &str) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .map_err(|e| anyhow::anyhow!("Invalid date '{}': {}", s, e))
}

pub(crate) fn parse_voucher_id(s: &str) -> Result<VoucherId> {
    Ok(s.parse()?)
}

/// ACCOUNT:SIDE:AMOUNT[:VATCODE], SIDE in d|dr|debit|c|cr|credit.
pub(crate) fn parse_line(raw: &str) -> Result<VoucherLine> {
    let parts: Vec<&str> = raw.splitn(4, ':').collect();
    anyhow::ensure!(
        parts.len() >= 3,
        "Invalid --line '{}': expected ACCOUNT:SIDE:AMOUNT[:VATCODE]",
        raw
    );
    let account: AccountNumber = parts[0]
        .parse()
        .with_context(|| format!("Invalid account number '{}'", parts[0]))?;
    let amount: Amount = parts[2]
        .parse()
        .with_context(|| format!("Invalid amount '{}'", parts[2]))?;
    let line = match parts[1].to_lowercase().as_str() {
        "d" | "dr" | "debit" => VoucherLine::debit(account, amount),
        "c" | "cr" | "credit" => VoucherLine::credit(account, amount),
        other => anyhow::bail!("Unknown side '{}': use d/debit or c/credit", other),
    };
    with_vat_code(line, parts.get(3).copied())
}

fn with_vat_code(line: VoucherLine, code: Option<&str>) -> Result<VoucherLine> {
    match code {
        None => Ok(line),
        Some(code) => {
            let vat: VatCode = code
                .parse()
                .with_context(|| format!("Invalid VAT code '{code}'"))?;
            Ok(line.with_vat_code(vat))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_line_with_vat_code_sets_code() {
        let line = parse_line("3001:c:100:out25").unwrap();
        assert_eq!(line.vat_code, Some(VatCode::Out25));
        assert!(line.debit.is_zero());
    }

    #[test]
    fn test_parse_line_without_vat_code_leaves_none() {
        assert_eq!(parse_line("1930:d:5").unwrap().vat_code, None);
    }

    #[test]
    fn test_parse_line_two_fields_fails() {
        assert!(parse_line("1930:d").is_err());
    }
}
