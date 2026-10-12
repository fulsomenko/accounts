use accounting_core::Decimal;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// SIE format versions (Swedish Standard Import Export)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SieVersion {
    Type1 = 1,
    Type2 = 2,
    Type3 = 3,
    Type4 = 4,
    Type5 = 5,
}

/// SIE file encoding
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SieEncoding {
    Pc8,
    Ansi,
    Utf8,
    Mac,
}

impl SieEncoding {
    pub fn label(&self) -> &'static str {
        match self {
            SieEncoding::Pc8 => "PC8",
            SieEncoding::Ansi => "ANSI",
            SieEncoding::Utf8 => "UTF8",
            SieEncoding::Mac => "MAC",
        }
    }
}

/// Swedish account types as used in SIE format
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SieAccountType {
    Asset,     // T — Tillgång
    Liability, // S — Skuld
    Equity,    // K — Kapital
    Revenue,   // I — Intäkt
    Expense,   // U — Utgift
}

impl SieAccountType {
    pub fn code(&self) -> &'static str {
        match self {
            SieAccountType::Asset => "T",
            SieAccountType::Liability => "S",
            SieAccountType::Equity => "K",
            SieAccountType::Revenue => "I",
            SieAccountType::Expense => "U",
        }
    }
}

/// Chart-of-accounts type (BAS version)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChartType {
    Bas95,
    Bas96,
    Bas97,
    EuBas97,
    Bas2007,
}

impl ChartType {
    pub fn label(&self) -> &'static str {
        match self {
            ChartType::Bas95 => "BAS95",
            ChartType::Bas96 => "BAS96",
            ChartType::Bas97 => "BAS97",
            ChartType::EuBas97 => "EUBAS97",
            ChartType::Bas2007 => "BAS2007",
        }
    }
}

/// A SIE account entry (#KONTO)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SieAccount {
    pub account_number: u32,
    pub account_name: String,
    pub account_type: Option<SieAccountType>,
    pub sru_code: Option<u32>,
}

/// A SIE balance entry (#IB or #UB)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SieBalance {
    pub year_index: i32, // 0 = current year, -1 = previous
    pub account_number: u32,
    pub amount: Decimal,
    pub quantity: Option<Decimal>,
}

/// A SIE transaction line (#TRANS)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SieTransactionLine {
    pub account_number: u32,
    pub dimensions: Vec<(u32, String)>, // (dimension number, object id)
    pub amount: Decimal,
    pub transaction_date: Option<NaiveDate>,
    pub description: Option<String>,
    pub quantity: Option<Decimal>,
    pub sign: Option<String>,
}

/// A SIE voucher (#VER)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SieVoucher {
    pub series: String,
    pub voucher_number: Option<u32>,
    pub entry_date: NaiveDate,
    pub description: String,
    pub registration_date: Option<NaiveDate>,
    pub created_by: Option<String>,
    pub transactions: Vec<SieTransactionLine>,
}

/// Complete SIE document
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SieDocument {
    pub version: SieVersion,
    pub encoding: SieEncoding,
    pub program_name: String,
    pub program_version: String,
    pub generated_date: NaiveDate,
    pub company_name: String,
    pub organization_number: Option<String>,
    pub fiscal_year_start: NaiveDate,
    pub fiscal_year_end: NaiveDate,
    pub chart_type: Option<ChartType>,
    pub accounts: Vec<SieAccount>,
    pub opening_balances: Vec<SieBalance>,
    pub closing_balances: Vec<SieBalance>,
    pub vouchers: Vec<SieVoucher>,
}

impl SieDocument {
    /// Validate that all voucher transactions balance (debits = credits)
    pub fn validate(&self) -> Vec<String> {
        let mut errors = Vec::new();
        for (i, voucher) in self.vouchers.iter().enumerate() {
            let sum: Decimal = voucher.transactions.iter().map(|t| t.amount).sum();
            if sum != Decimal::ZERO {
                errors.push(format!(
                    "Voucher {} ({}) does not balance: sum = {}",
                    i + 1,
                    voucher.description,
                    sum
                ));
            }
        }
        errors
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn make_document(vouchers: Vec<SieVoucher>) -> SieDocument {
        SieDocument {
            version: SieVersion::Type4,
            encoding: SieEncoding::Utf8,
            program_name: "test".into(),
            program_version: "1.0".into(),
            generated_date: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            company_name: "Test AB".into(),
            organization_number: None,
            fiscal_year_start: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            fiscal_year_end: NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(),
            chart_type: None,
            accounts: Vec::new(),
            opening_balances: Vec::new(),
            closing_balances: Vec::new(),
            vouchers,
        }
    }

    fn make_transaction(amount: i64) -> SieTransactionLine {
        SieTransactionLine {
            account_number: 1930,
            dimensions: Vec::new(),
            amount: Decimal::new(amount, 0),
            transaction_date: None,
            description: None,
            quantity: None,
            sign: None,
        }
    }

    #[test]
    fn test_sie_account_type_asset_code() {
        assert_eq!(SieAccountType::Asset.code(), "T");
        assert_eq!(SieAccountType::Liability.code(), "S");
        assert_eq!(SieAccountType::Equity.code(), "K");
        assert_eq!(SieAccountType::Revenue.code(), "I");
        assert_eq!(SieAccountType::Expense.code(), "U");
    }

    #[test]
    fn test_sie_document_validate_balanced_voucher_returns_empty_errors() {
        let voucher = SieVoucher {
            series: "A".into(),
            voucher_number: Some(1),
            entry_date: NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(),
            description: "Test".into(),
            registration_date: None,
            created_by: None,
            transactions: vec![make_transaction(1000), make_transaction(-1000)],
        };
        let doc = make_document(vec![voucher]);
        let errors = doc.validate();
        assert!(errors.is_empty(), "balanced voucher should have no errors");
    }

    #[test]
    fn test_sie_document_validate_imbalanced_voucher_returns_error() {
        let voucher = SieVoucher {
            series: "A".into(),
            voucher_number: Some(1),
            entry_date: NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(),
            description: "Imbalanced".into(),
            registration_date: None,
            created_by: None,
            transactions: vec![make_transaction(1000), make_transaction(-900)],
        };
        let doc = make_document(vec![voucher]);
        let errors = doc.validate();
        assert_eq!(
            errors.len(),
            1,
            "imbalanced voucher should produce one error"
        );
    }
}
