use super::vat_boxes::default_vat_box;
use crate::account_number::{AccountClass, AccountNumber};
use crate::codes::SruCode;
use crate::moms::MomsRuta;
use accounting_core::{AccountingError, AccountingResult};
use serde::{Deserialize, Serialize};

/// A chart-of-accounts entry. Class is derived from the number, never stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub number: AccountNumber,
    pub name: String,
    pub sru_code: Option<SruCode>,
    pub vat_box: Option<MomsRuta>,
    pub active: bool,
}

impl Account {
    /// Trims `name`; rejects blank names and control characters with `InvalidInput`.
    /// `vat_box` defaults to `default_vat_box(number)`, `sru_code` to None, `active` to true.
    pub fn new(number: AccountNumber, name: &str) -> AccountingResult<Account> {
        let name = name.trim();
        if name.is_empty() || name.chars().any(char::is_control) {
            return Err(AccountingError::InvalidInput {
                message: "account name must be non-blank without control characters".to_string(),
            });
        }
        Ok(Account {
            number,
            name: name.to_string(),
            sru_code: None,
            vat_box: default_vat_box(number),
            active: true,
        })
    }

    pub fn with_sru_code(self, sru_code: Option<SruCode>) -> Account {
        Account { sru_code, ..self }
    }

    pub fn with_vat_box(self, vat_box: Option<MomsRuta>) -> Account {
        Account { vat_box, ..self }
    }

    pub fn class(&self) -> AccountClass {
        self.number.class()
    }

    pub fn deactivate(&mut self) {
        self.active = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(v: u16) -> AccountNumber {
        AccountNumber::new(v).unwrap()
    }

    #[test]
    fn test_account_new_trims_name_and_defaults() {
        let a = Account::new(n(1930), " Företagskonto ").unwrap();
        assert_eq!(a.name, "Företagskonto");
        assert_eq!(a.sru_code, None);
        assert_eq!(a.vat_box, None);
        assert!(a.active);
    }

    #[test]
    fn test_account_new_rejects_blank_and_control_chars() {
        for bad in ["", "   ", "a\nb"] {
            assert!(matches!(
                Account::new(n(1930), bad),
                Err(AccountingError::InvalidInput { .. })
            ));
        }
    }

    #[test]
    fn test_account_new_assigns_default_vat_box() {
        assert_eq!(
            Account::new(n(2611), "x").unwrap().vat_box,
            Some(MomsRuta::R10)
        );
        assert_eq!(
            Account::new(n(2645), "x").unwrap().vat_box,
            Some(MomsRuta::R48)
        );
    }

    #[test]
    fn test_account_class_is_derived_from_number() {
        let a = Account::new(n(2640), "Ingående moms").unwrap();
        assert_eq!(a.class(), AccountClass::Liability);
    }
}
