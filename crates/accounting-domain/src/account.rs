use accounting_core::Decimal;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Swedish BAS account type categories
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountType {
    Assets,
    Liabilities,
    Equity,
    Revenue,
    Expenses,
}

impl std::fmt::Display for AccountType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AccountType::Assets => write!(f, "assets"),
            AccountType::Liabilities => write!(f, "liabilities"),
            AccountType::Equity => write!(f, "equity"),
            AccountType::Revenue => write!(f, "revenue"),
            AccountType::Expenses => write!(f, "expenses"),
        }
    }
}

/// A chart-of-accounts entry (Swedish BAS)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub account_number: u32,
    pub account_name: String,
    pub account_type: AccountType,
    pub account_group: Option<String>,
    pub vat_code: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

impl Account {
    pub fn new(
        account_number: u32,
        account_name: impl Into<String>,
        account_type: AccountType,
    ) -> Self {
        Self {
            account_number,
            account_name: account_name.into(),
            account_type,
            account_group: None,
            vat_code: None,
            is_active: true,
            created_at: Utc::now(),
        }
    }
}

/// Running balance for an account
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountBalance {
    pub account_number: u32,
    pub current_balance: Decimal,
    pub ytd_debit_total: Decimal,
    pub ytd_credit_total: Decimal,
    pub opening_balance: Decimal,
    pub last_transaction_date: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
}

impl AccountBalance {
    pub fn new(account_number: u32, opening_balance: Decimal) -> Self {
        Self {
            account_number,
            current_balance: opening_balance,
            ytd_debit_total: Decimal::ZERO,
            ytd_credit_total: Decimal::ZERO,
            opening_balance,
            last_transaction_date: None,
            updated_at: Utc::now(),
        }
    }
}

/// Swedish BAS chart-of-accounts (representative subset)
pub fn default_bas_accounts() -> Vec<Account> {
    use AccountType::*;
    vec![
        // Assets (1000–1999)
        Account::new(1010, "Kassa", Assets),
        Account::new(1920, "PlusGiro", Assets),
        Account::new(1930, "Bankkonto", Assets),
        Account::new(1500, "Kundfordringar", Assets),
        Account::new(1510, "Kundfordringar, nettovärde", Assets),
        // Liabilities (2000–2999)
        Account::new(2440, "Leverantörsskulder", Liabilities),
        Account::new(2610, "Utgående moms, 25%", Liabilities),
        Account::new(2620, "Utgående moms, 12%", Liabilities),
        Account::new(2630, "Utgående moms, 6%", Liabilities),
        Account::new(2640, "Ingående moms", Liabilities),
        Account::new(2650, "Momsredovisning", Liabilities),
        // Equity (2000–2099 in BAS)
        Account::new(2010, "Eget kapital", Equity),
        Account::new(2099, "Årets resultat", Equity),
        // Revenue (3000–3999)
        Account::new(3001, "Försäljning, Sverige", Revenue),
        Account::new(3002, "Försäljning, EU", Revenue),
        Account::new(3003, "Försäljning, export", Revenue),
        Account::new(3040, "Försäljning tjänster", Revenue),
        Account::new(3041, "Konsulttjänster", Revenue),
        // Expenses (4000–7999)
        Account::new(4010, "Inköp av varor", Expenses),
        Account::new(5010, "Lokalkostnader", Expenses),
        Account::new(5020, "El och uppvärmning", Expenses),
        Account::new(5060, "Städning", Expenses),
        Account::new(5400, "Förbrukningsinventarier", Expenses),
        Account::new(5410, "Förbrukningsmaterial", Expenses),
        Account::new(5460, "Programvaror", Expenses),
        Account::new(5800, "Resekostnader", Expenses),
        Account::new(5830, "Kost och logi", Expenses),
        Account::new(6010, "Telefon", Expenses),
        Account::new(6030, "Datakommunikation", Expenses),
        Account::new(6070, "Representation", Expenses),
        Account::new(6210, "Marknadsföring", Expenses),
        Account::new(6420, "Revision och redovisning", Expenses),
        Account::new(6430, "Juridiska tjänster", Expenses),
        Account::new(6570, "Bankavgifter", Expenses),
        Account::new(7010, "Löner", Expenses),
        Account::new(7510, "Arbetsgivaravgifter", Expenses),
        Account::new(8410, "Räntekostnader", Expenses),
        Account::new(8910, "Inkomstskatt", Expenses),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_account_new_sets_is_active_true() {
        let account = Account::new(1930, "Bankkonto", AccountType::Assets);
        assert!(account.is_active);
    }

    #[test]
    fn test_account_balance_new_initialises_zeroes_except_opening() {
        let balance = AccountBalance::new(1930, Decimal::new(500, 0));
        assert_eq!(balance.current_balance, Decimal::new(500, 0));
        assert_eq!(balance.ytd_debit_total, Decimal::ZERO);
        assert_eq!(balance.ytd_credit_total, Decimal::ZERO);
        assert_eq!(balance.opening_balance, Decimal::new(500, 0));
        assert!(balance.last_transaction_date.is_none());
    }

    #[test]
    fn test_default_bas_accounts_contains_bank_account() {
        let accounts = default_bas_accounts();
        let bank = accounts.iter().find(|a| a.account_number == 1930);
        assert!(bank.is_some(), "BAS should include account 1930 (Bankkonto)");
        assert_eq!(bank.unwrap().account_type, AccountType::Assets);
    }

    #[test]
    fn test_default_bas_accounts_has_non_empty_list() {
        let accounts = default_bas_accounts();
        assert!(!accounts.is_empty(), "BAS accounts should not be empty");
        assert!(accounts.len() > 10, "should have many BAS accounts");
    }
}
