use accounting_core::AccountingError;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Verifikationsserie (voucher series), 1..=8 chars of [A-Z0-9].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct SeriesCode(String);

impl SeriesCode {
    /// Verifikationsserie, 1..=8 chars of [A-Z0-9].
    pub fn new(code: &str) -> accounting_core::AccountingResult<SeriesCode> {
        if code.is_empty() || code.len() > 8 {
            return Err(AccountingError::InvalidInput {
                message: "series code must be 1-8 characters".to_string(),
            });
        }
        if !code
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        {
            return Err(AccountingError::InvalidInput {
                message: "series code must contain only uppercase letters and digits".to_string(),
            });
        }
        Ok(SeriesCode(code.to_string()))
    }

    pub fn opening_balances() -> SeriesCode {
        SeriesCode("IB".to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for SeriesCode {
    fn default() -> Self {
        SeriesCode("A".to_string())
    }
}

impl TryFrom<String> for SeriesCode {
    type Error = AccountingError;

    fn try_from(value: String) -> accounting_core::AccountingResult<Self> {
        Self::new(&value)
    }
}

impl From<SeriesCode> for String {
    fn from(sc: SeriesCode) -> Self {
        sc.0
    }
}

impl fmt::Display for SeriesCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// SRU field code (Skatteverket), 1000..=9999 (4 digits).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "u16", into = "u16")]
pub struct SruCode(u16);

impl SruCode {
    pub fn new(code: u16) -> accounting_core::AccountingResult<SruCode> {
        if !(1000..=9999).contains(&code) {
            return Err(AccountingError::InvalidInput {
                message: "SRU code must be 1000-9999".to_string(),
            });
        }
        Ok(SruCode(code))
    }

    pub const fn get(self) -> u16 {
        self.0
    }
}

impl TryFrom<u16> for SruCode {
    type Error = AccountingError;

    fn try_from(value: u16) -> accounting_core::AccountingResult<Self> {
        Self::new(value)
    }
}

impl From<SruCode> for u16 {
    fn from(sc: SruCode) -> Self {
        sc.0
    }
}

impl FromStr for SruCode {
    type Err = AccountingError;

    fn from_str(s: &str) -> accounting_core::AccountingResult<Self> {
        let trimmed = s.trim();
        let code: u16 = trimmed.parse().map_err(|_| AccountingError::InvalidInput {
            message: format!("invalid SRU code: '{}'", trimmed),
        })?;
        Self::new(code)
    }
}

impl fmt::Display for SruCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_series_code_accepts_uppercase_alnum_up_to_eight() {
        assert_eq!(SeriesCode::new("A").unwrap().as_str(), "A");
        assert_eq!(SeriesCode::new("IB").unwrap().as_str(), "IB");
        assert_eq!(SeriesCode::new("B2").unwrap().as_str(), "B2");
        assert_eq!(SeriesCode::new("ABCDEFGH").unwrap().as_str(), "ABCDEFGH");
    }

    #[test]
    fn test_series_code_rejects_lowercase_empty_long_and_symbols() {
        assert!(matches!(
            SeriesCode::new("a"),
            Err(AccountingError::InvalidInput { .. })
        ));
        assert!(matches!(
            SeriesCode::new(""),
            Err(AccountingError::InvalidInput { .. })
        ));
        assert!(matches!(
            SeriesCode::new("ABCDEFGHI"),
            Err(AccountingError::InvalidInput { .. })
        ));
        assert!(matches!(
            SeriesCode::new("A-1"),
            Err(AccountingError::InvalidInput { .. })
        ));
        assert!(matches!(
            SeriesCode::new("Å"),
            Err(AccountingError::InvalidInput { .. })
        ));
        assert!(matches!(
            SeriesCode::new(" A "),
            Err(AccountingError::InvalidInput { .. })
        ));
        assert!(matches!(
            SeriesCode::new("A "),
            Err(AccountingError::InvalidInput { .. })
        ));
    }

    #[test]
    fn test_series_code_default_is_a_and_opening_is_ib() {
        assert_eq!(SeriesCode::default().as_str(), "A");
        assert_eq!(SeriesCode::opening_balances().as_str(), "IB");
    }

    #[test]
    fn test_sru_code_range() {
        assert!(matches!(
            SruCode::new(999),
            Err(AccountingError::InvalidInput { .. })
        ));
        assert!(matches!(
            SruCode::new(10000),
            Err(AccountingError::InvalidInput { .. })
        ));
        let code = SruCode::new(7281).unwrap();
        assert_eq!(code.get(), 7281);
        assert_eq!(code.to_string(), "7281");
    }
}
