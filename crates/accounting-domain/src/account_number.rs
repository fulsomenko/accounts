use accounting_core::AccountingError;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Swedish account number, 1000..=8999.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "u16", into = "u16")]
pub struct AccountNumber(u16);

impl AccountNumber {
    pub const MIN: u16 = 1000;
    pub const MAX: u16 = 8999;

    pub fn new(number: u16) -> accounting_core::AccountingResult<AccountNumber> {
        if !(Self::MIN..=Self::MAX).contains(&number) {
            return Err(AccountingError::InvalidAccountNumber {
                account_number: u32::from(number),
            });
        }
        Ok(AccountNumber(number))
    }

    pub const fn get(self) -> u16 {
        self.0
    }

    pub fn class(self) -> AccountClass {
        AccountClass::of(self)
    }
}

impl TryFrom<u16> for AccountNumber {
    type Error = AccountingError;

    fn try_from(value: u16) -> accounting_core::AccountingResult<Self> {
        Self::new(value)
    }
}

impl From<AccountNumber> for u16 {
    fn from(an: AccountNumber) -> Self {
        an.0
    }
}

impl FromStr for AccountNumber {
    type Err = AccountingError;

    fn from_str(s: &str) -> accounting_core::AccountingResult<Self> {
        let trimmed = s.trim();
        let number: u16 = trimmed.parse().map_err(|_| AccountingError::InvalidInput {
            message: format!("invalid account number: '{}'", trimmed),
        })?;
        Self::new(number)
    }
}

impl fmt::Display for AccountNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Account classification derived from account number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountClass {
    Asset,
    Equity,
    Liability,
    Revenue,
    Expense,
    FinancialItem,
    FinancialExpense,
    Appropriation,
    Tax,
    Result,
}

impl AccountClass {
    pub fn of(number: AccountNumber) -> AccountClass {
        match number.get() {
            1000..=1999 => AccountClass::Asset,
            2000..=2099 => AccountClass::Equity,
            2100..=2999 => AccountClass::Liability,
            3000..=3999 => AccountClass::Revenue,
            4000..=7999 => AccountClass::Expense,
            8000..=8399 | 8500..=8799 => AccountClass::FinancialItem,
            8400..=8499 => AccountClass::FinancialExpense,
            8800..=8899 => AccountClass::Appropriation,
            8900..=8989 => AccountClass::Tax,
            _ => AccountClass::Result,
        }
    }

    pub fn is_balance_account(self) -> bool {
        matches!(
            self,
            AccountClass::Asset | AccountClass::Equity | AccountClass::Liability
        )
    }

    pub fn is_result_account(self) -> bool {
        !self.is_balance_account()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_account_class_of_every_range_boundary() {
        assert_eq!(AccountClass::of(AccountNumber(1000)), AccountClass::Asset);
        assert_eq!(AccountClass::of(AccountNumber(1999)), AccountClass::Asset);
        assert_eq!(AccountClass::of(AccountNumber(2000)), AccountClass::Equity);
        assert_eq!(AccountClass::of(AccountNumber(2099)), AccountClass::Equity);
        assert_eq!(
            AccountClass::of(AccountNumber(2100)),
            AccountClass::Liability
        );
        assert_eq!(
            AccountClass::of(AccountNumber(2999)),
            AccountClass::Liability
        );
        assert_eq!(AccountClass::of(AccountNumber(3000)), AccountClass::Revenue);
        assert_eq!(AccountClass::of(AccountNumber(3999)), AccountClass::Revenue);
        assert_eq!(AccountClass::of(AccountNumber(4000)), AccountClass::Expense);
        assert_eq!(AccountClass::of(AccountNumber(7999)), AccountClass::Expense);
        assert_eq!(
            AccountClass::of(AccountNumber(8000)),
            AccountClass::FinancialItem
        );
        assert_eq!(
            AccountClass::of(AccountNumber(8399)),
            AccountClass::FinancialItem
        );
        assert_eq!(
            AccountClass::of(AccountNumber(8400)),
            AccountClass::FinancialExpense
        );
        assert_eq!(
            AccountClass::of(AccountNumber(8499)),
            AccountClass::FinancialExpense
        );
        assert_eq!(
            AccountClass::of(AccountNumber(8500)),
            AccountClass::FinancialItem
        );
        assert_eq!(
            AccountClass::of(AccountNumber(8799)),
            AccountClass::FinancialItem
        );
        assert_eq!(
            AccountClass::of(AccountNumber(8800)),
            AccountClass::Appropriation
        );
        assert_eq!(
            AccountClass::of(AccountNumber(8899)),
            AccountClass::Appropriation
        );
        assert_eq!(AccountClass::of(AccountNumber(8900)), AccountClass::Tax);
        assert_eq!(AccountClass::of(AccountNumber(8989)), AccountClass::Tax);
        assert_eq!(AccountClass::of(AccountNumber(8990)), AccountClass::Result);
        assert_eq!(AccountClass::of(AccountNumber(8999)), AccountClass::Result);
    }

    #[test]
    fn test_account_number_rejects_out_of_range() {
        assert!(matches!(
            AccountNumber::new(0),
            Err(AccountingError::InvalidAccountNumber { account_number: 0 })
        ));
        assert!(matches!(
            AccountNumber::new(999),
            Err(AccountingError::InvalidAccountNumber {
                account_number: 999
            })
        ));
        assert!(matches!(
            AccountNumber::new(9000),
            Err(AccountingError::InvalidAccountNumber {
                account_number: 9000
            })
        ));
        assert!(matches!(
            AccountNumber::new(u16::MAX),
            Err(AccountingError::InvalidAccountNumber { .. })
        ));
    }

    #[test]
    fn test_account_number_from_str_trims_and_rejects_non_digits() {
        assert_eq!(AccountNumber::from_str(" 1930 ").unwrap().get(), 1930);
        assert!(matches!(
            AccountNumber::from_str("19a0"),
            Err(AccountingError::InvalidInput { .. })
        ));
        assert!(matches!(
            AccountNumber::from_str(""),
            Err(AccountingError::InvalidInput { .. })
        ));
        assert!(matches!(
            AccountNumber::from_str("9999"),
            Err(AccountingError::InvalidAccountNumber { .. })
        ));
    }

    #[test]
    fn test_balance_and_result_partition() {
        assert!(AccountClass::Asset.is_balance_account());
        assert!(AccountClass::Equity.is_balance_account());
        assert!(AccountClass::Liability.is_balance_account());
        assert!(!AccountClass::Revenue.is_balance_account());
        assert!(!AccountClass::Expense.is_balance_account());
        assert!(!AccountClass::FinancialItem.is_balance_account());
        assert!(!AccountClass::FinancialExpense.is_balance_account());
        assert!(!AccountClass::Appropriation.is_balance_account());
        assert!(!AccountClass::Tax.is_balance_account());
        assert!(!AccountClass::Result.is_balance_account());

        assert!(!AccountClass::Asset.is_result_account());
        assert!(!AccountClass::Equity.is_result_account());
        assert!(!AccountClass::Liability.is_result_account());
        assert!(AccountClass::Revenue.is_result_account());
        assert!(AccountClass::Expense.is_result_account());

        assert!(AccountNumber(1930).class().is_balance_account());
        assert!(AccountNumber(2081).class().is_balance_account());
        assert!(AccountNumber(2440).class().is_balance_account());
        assert!(AccountNumber(3001).class().is_result_account());
        assert!(AccountNumber(4010).class().is_result_account());
        assert!(AccountNumber(8310).class().is_result_account());
        assert!(AccountNumber(8410).class().is_result_account());
        assert!(AccountNumber(8810).class().is_result_account());
        assert!(AccountNumber(8910).class().is_result_account());
        assert!(AccountNumber(8999).class().is_result_account());
    }

    #[test]
    fn test_account_number_serde_rejects_out_of_range() {
        assert!(serde_json::from_str::<AccountNumber>("999").is_err());
        let json_val = serde_json::to_string(&AccountNumber::new(1930).unwrap()).unwrap();
        assert_eq!(json_val, "1930");
        assert_eq!(
            serde_json::from_str::<AccountNumber>("1930").unwrap().get(),
            1930
        );
    }
}
