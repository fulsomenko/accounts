use accounting_domain::voucher::VoucherLine;
use accounting_domain::{AccountNumber, Amount, VatCode, VoucherId};
use chrono::NaiveDate;

pub(crate) fn parse_date(s: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|e| format!("Invalid date '{s}': {e}"))
}

pub(crate) fn parse_voucher_id(s: &str) -> Result<VoucherId, String> {
    s.parse()
        .map_err(|e| format!("Invalid voucher id '{s}': {e}"))
}

/// FIELD=AMOUNT in whole kronor.
pub(crate) fn parse_adjustment(s: &str) -> Result<(u16, i64), String> {
    let invalid = || format!("invalid adjustment {s:?}: expected FIELD=AMOUNT");
    let (field, amount) = s.split_once('=').ok_or_else(invalid)?;
    let code = field.trim().parse().map_err(|_| invalid())?;
    let value = amount.trim().parse().map_err(|_| invalid())?;
    Ok((code, value))
}

/// ACCOUNT:SIDE:AMOUNT[:VATCODE], SIDE in d|dr|debit|c|cr|credit.
pub(crate) fn parse_line(raw: &str) -> Result<VoucherLine, String> {
    let parts: Vec<&str> = raw.splitn(4, ':').collect();
    if parts.len() < 3 {
        return Err(format!(
            "Invalid --line '{raw}': expected ACCOUNT:SIDE:AMOUNT[:VATCODE]"
        ));
    }
    let account: AccountNumber = parts[0]
        .parse()
        .map_err(|e| format!("Invalid account number '{}': {e}", parts[0]))?;
    let amount: Amount = parts[2]
        .parse()
        .map_err(|e| format!("Invalid amount '{}': {e}", parts[2]))?;
    if amount.is_negative() {
        return Err(format!(
            "negative amount {amount}: the side is given by d or c"
        ));
    }
    let line = match parts[1].to_lowercase().as_str() {
        "d" | "dr" | "debit" => VoucherLine::debit(account, amount),
        "c" | "cr" | "credit" => VoucherLine::credit(account, amount),
        other => return Err(format!("Unknown side '{other}': use d/debit or c/credit")),
    };
    with_vat_code(line, parts.get(3).copied())
}

fn with_vat_code(line: VoucherLine, code: Option<&str>) -> Result<VoucherLine, String> {
    match code {
        None => Ok(line),
        Some(code) => {
            let vat: VatCode = code
                .parse()
                .map_err(|e| format!("Invalid VAT code '{code}': {e}"))?;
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

    #[test]
    fn test_parse_line_accepts_debit_credit_aliases_and_vat_code() {
        for side in ["d", "dr", "debit", "D"] {
            assert!(!parse_line(&format!("1930:{side}:5"))
                .unwrap()
                .debit
                .is_zero());
        }
        for side in ["c", "cr", "credit"] {
            assert!(!parse_line(&format!("1930:{side}:5"))
                .unwrap()
                .credit
                .is_zero());
        }
        assert_eq!(
            parse_line("3001:c:100:out25").unwrap().vat_code,
            Some(VatCode::Out25)
        );
    }

    #[test]
    fn test_parse_line_rejects_negative_amount() {
        let err = parse_line("1930:d:-5").unwrap_err();
        assert!(err.contains("the side is given by d or c"), "{err}");
    }

    #[test]
    fn test_parse_date_rejects_non_iso() {
        assert!(parse_date("2026-03-15").is_ok());
        assert!(parse_date("15/03/2026").is_err());
        assert!(parse_date("2026-13-01").is_err());
    }

    #[test]
    fn test_parse_adjustment_splits_field_and_amount() {
        assert_eq!(parse_adjustment("7653=1200"), Ok((7653, 1200)));
        assert!(parse_adjustment("7653:1200")
            .unwrap_err()
            .contains("FIELD=AMOUNT"));
    }
}
