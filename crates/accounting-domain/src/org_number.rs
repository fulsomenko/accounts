use accounting_core::AccountingError;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Swedish organisationsnummer (organisation number), stored as 10 ASCII digits.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct OrgNumber(String);

impl OrgNumber {
    /// Accepts "NNNNNNNNNN" or "NNNNNN-NNNN" (surrounding whitespace trimmed).
    pub fn parse(input: &str) -> accounting_core::AccountingResult<OrgNumber> {
        let trimmed = input.trim();
        let digits_only = strip_hyphen(trimmed)?;
        let digits = digits_array(&digits_only)?;

        if digits[2] < 2 {
            return Err(AccountingError::InvalidInput {
                message: "organisationsnummer third digit must be >= 2".to_string(),
            });
        }

        if !luhn_valid(&digits) {
            return Err(AccountingError::InvalidInput {
                message: "organisationsnummer failed Luhn check".to_string(),
            });
        }

        Ok(OrgNumber(digits_only))
    }

    /// Returns the 10 digits as a string without hyphen.
    pub fn digits(&self) -> &str {
        &self.0
    }
}

fn strip_hyphen(input: &str) -> accounting_core::AccountingResult<String> {
    match input.split_once('-') {
        Some((a, b)) if a.len() == 6 => Ok(format!("{a}{b}")),
        Some(_) => Err(AccountingError::InvalidInput {
            message: "organisationsnummer format must be NNNNNN-NNNN".to_string(),
        }),
        None => Ok(input.to_string()),
    }
}

fn digits_array(input: &str) -> accounting_core::AccountingResult<[u8; 10]> {
    let bytes = input.as_bytes();
    if bytes.len() != 10 || !bytes.iter().all(u8::is_ascii_digit) {
        return Err(AccountingError::InvalidInput {
            message: "organisationsnummer must be 10 digits".to_string(),
        });
    }
    let mut digits = [0u8; 10];
    for (slot, &b) in digits.iter_mut().zip(bytes) {
        *slot = b - b'0';
    }
    Ok(digits)
}

fn luhn_valid(digits: &[u8; 10]) -> bool {
    let sum: u32 = digits[..9]
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let p = u32::from(*d) * if i % 2 == 0 { 2 } else { 1 };
            p / 10 + p % 10
        })
        .sum();
    (10 - sum % 10) % 10 == u32::from(digits[9])
}

impl fmt::Display for OrgNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", &self.0[..6], &self.0[6..])
    }
}

impl FromStr for OrgNumber {
    type Err = AccountingError;

    fn from_str(s: &str) -> accounting_core::AccountingResult<Self> {
        Self::parse(s)
    }
}

impl TryFrom<String> for OrgNumber {
    type Error = AccountingError;

    fn try_from(value: String) -> accounting_core::AccountingResult<Self> {
        Self::parse(&value)
    }
}

impl From<OrgNumber> for String {
    fn from(on: OrgNumber) -> Self {
        on.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_org_number_accepts_luhn_valid_with_and_without_hyphen() {
        let with_hyphen = OrgNumber::parse("202100-5489").unwrap();
        let without_hyphen = OrgNumber::parse("2021005489").unwrap();
        let with_spaces = OrgNumber::parse(" 556036-0793 ").unwrap();

        assert_eq!(with_hyphen.digits(), "2021005489");
        assert_eq!(without_hyphen.digits(), "2021005489");
        assert_eq!(with_spaces.digits(), "5560360793");
        assert_eq!(with_hyphen.to_string(), "202100-5489");
    }

    #[test]
    fn test_org_number_rejects_bad_check_digit() {
        assert!(matches!(
            OrgNumber::parse("556036-0794"),
            Err(AccountingError::InvalidInput { .. })
        ));
    }

    #[test]
    fn test_org_number_rejects_personnummer() {
        assert!(matches!(
            OrgNumber::parse("811218-9876"),
            Err(AccountingError::InvalidInput { .. })
        ));
    }

    #[test]
    fn test_org_number_rejects_bad_format() {
        assert!(matches!(
            OrgNumber::parse("55603607"),
            Err(AccountingError::InvalidInput { .. })
        ));
        assert!(matches!(
            OrgNumber::parse("5560360793X"),
            Err(AccountingError::InvalidInput { .. })
        ));
        assert!(matches!(
            OrgNumber::parse("55603-60793"),
            Err(AccountingError::InvalidInput { .. })
        ));
        assert!(matches!(
            OrgNumber::parse("16556036-0793"),
            Err(AccountingError::InvalidInput { .. })
        ));
        assert!(matches!(
            OrgNumber::parse(""),
            Err(AccountingError::InvalidInput { .. })
        ));
    }

    #[test]
    fn test_org_number_serde_is_ten_digits() {
        let org = OrgNumber::parse("202100-5489").unwrap();
        let json = serde_json::to_string(&org).unwrap();
        assert_eq!(json, "\"2021005489\"");
        let parsed: OrgNumber = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.digits(), "2021005489");
        assert!(serde_json::from_str::<OrgNumber>("\"556036-0794\"").is_err());
    }
}
