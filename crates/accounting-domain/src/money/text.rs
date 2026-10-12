use super::Amount;
use accounting_core::AccountingError;
use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

/// Parsed input at or above this many kronor is rejected.
pub const PARSE_LIMIT_KRONOR: i64 = 1_000_000_000_000_000;

fn invalid(input: &str) -> AccountingError {
    AccountingError::InvalidAmount {
        amount: input.to_string(),
    }
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn is_plain_decimal(s: &str) -> bool {
    let body = s.strip_prefix('-').unwrap_or(s);
    let mut parts = body.split(['.', ',']);
    let (int, frac, extra) = (parts.next(), parts.next(), parts.next());
    let has_sep = body.contains('.') || body.contains(',');
    extra.is_none()
        && int.is_some_and(all_digits)
        && match frac {
            Some(f) => all_digits(f),
            None => !has_sep,
        }
}

impl fmt::Display for Amount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&self.0.to_string())
    }
}

impl FromStr for Amount {
    type Err = AccountingError;

    fn from_str(input: &str) -> Result<Amount, AccountingError> {
        let cleaned: String = input
            .chars()
            .filter(|c| *c != ' ' && *c != '\u{a0}')
            .collect();
        if !is_plain_decimal(&cleaned) || (cleaned.contains('.') && cleaned.contains(',')) {
            return Err(invalid(input));
        }
        let value = Decimal::from_str(&cleaned.replace(',', ".")).map_err(|_| invalid(input))?;
        if value.abs() >= Decimal::from(PARSE_LIMIT_KRONOR) {
            return Err(invalid(input));
        }
        Ok(Amount::new(value))
    }
}

fn group_thousands(digits: &str) -> String {
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

fn is_canonical(s: &str) -> bool {
    let body = s.strip_prefix('-').unwrap_or(s);
    let Some((int, frac)) = body.split_once('.') else {
        return false;
    };
    let int_ok = all_digits(int) && (int == "0" || !int.starts_with('0'));
    int_ok && frac.len() == 2 && all_digits(frac) && s != "-0.00"
}

impl Amount {
    /// Swedish UI format: "1 234,50" (ASCII space thousands separator, comma decimals).
    pub fn fmt_sek(&self) -> String {
        let text = self.to_string();
        let (sign, rest) = match text.strip_prefix('-') {
            Some(rest) => ("-", rest),
            None => ("", text.as_str()),
        };
        let (int, frac) = rest.split_once('.').unwrap_or((rest, "00"));
        format!("{sign}{},{frac}", group_thousands(int))
    }

    /// Strict wire/storage format: exactly what Display produces. Never rounds.
    pub fn from_canonical(input: &str) -> Result<Amount, AccountingError> {
        if !is_canonical(input) {
            return Err(invalid(input));
        }
        let value = Decimal::from_str(input).map_err(|_| invalid(input))?;
        Ok(Amount::normalized(value))
    }
}

impl Serialize for Amount {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Amount {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Amount, D::Error> {
        let raw = String::deserialize(d)?;
        Amount::from_canonical(&raw).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ore(n: i64) -> Amount {
        Amount::from_ore(n)
    }

    #[test]
    fn test_display_is_plain_with_dot_and_two_decimals() {
        assert_eq!(ore(123_450).to_string(), "1234.50");
        assert_eq!(ore(-50).to_string(), "-0.50");
    }

    #[test]
    fn test_display_honours_width() {
        assert_eq!(format!("{:>10}", ore(123_450)), "   1234.50");
    }

    #[test]
    fn test_fmt_sek_groups_thousands_with_space_and_comma_decimals() {
        assert_eq!(ore(123_456_780).fmt_sek(), "1 234 567,80");
        assert_eq!(ore(-123_450).fmt_sek(), "-1 234,50");
        assert_eq!(ore(99_900).fmt_sek(), "999,00");
        assert_eq!(ore(0).fmt_sek(), "0,00");
    }

    #[test]
    fn test_parse_accepts_dot_comma_and_spaces() {
        for s in ["1234.5", "1234,50", "1 234,50", "1\u{a0}234,50"] {
            assert_eq!(s.parse::<Amount>().unwrap(), ore(123_450), "{s}");
        }
    }

    #[test]
    fn test_parse_rounds_third_decimal_half_away() {
        assert_eq!("12.345".parse::<Amount>().unwrap(), ore(1_235));
        assert_eq!("-12.345".parse::<Amount>().unwrap(), ore(-1_235));
        assert_eq!("12.344".parse::<Amount>().unwrap(), ore(1_234));
    }

    #[test]
    fn test_parse_rejects_malformed() {
        for s in [
            "", "-", "abc", "1.2.3", "1,234.50", ".5", "5.", "+5", "1e5", "1_000",
        ] {
            match s.parse::<Amount>() {
                Err(AccountingError::InvalidAmount { amount }) => assert_eq!(amount, s),
                other => panic!("{s:?} gave {other:?}"),
            }
        }
    }

    #[test]
    fn test_parse_rejects_at_or_above_limit() {
        assert!("1000000000000000".parse::<Amount>().is_err());
        assert!("999999999999999.99".parse::<Amount>().is_ok());
    }

    #[test]
    fn test_from_canonical_rejects_non_canonical() {
        for s in ["1.5", "01.50", "1.500", "-0.00", "1,50", " 1.50"] {
            assert!(Amount::from_canonical(s).is_err(), "{s}");
        }
        for s in ["0.00", "-1.50", "1234.50"] {
            assert!(Amount::from_canonical(s).is_ok(), "{s}");
        }
    }

    #[test]
    fn test_serde_json_roundtrip_is_string() {
        let json = serde_json::to_string(&ore(123_450)).unwrap();
        assert_eq!(json, "\"1234.50\"");
        assert_eq!(serde_json::from_str::<Amount>(&json).unwrap(), ore(123_450));
    }

    #[test]
    fn test_serde_rejects_json_number() {
        assert!(serde_json::from_str::<Amount>("1234.5").is_err());
    }

    #[test]
    fn test_serde_rejects_three_decimals() {
        assert!(serde_json::from_str::<Amount>("\"1.005\"").is_err());
    }
}
