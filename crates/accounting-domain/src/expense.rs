use accounting_core::Decimal;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::vat::VatStatus;

/// Expense categories based on Swedish BAS chart of accounts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExpenseCategory {
    OfficeSupplies,
    Travel,
    Meals,
    Marketing,
    Software,
    Equipment,
    Rent,
    Utilities,
    Phone,
    Internet,
    Insurance,
    Consulting,
    Legal,
    Accounting,
    BankFees,
    Other,
}

impl ExpenseCategory {
    /// Swedish BAS account number for this category
    pub fn bas_account(&self) -> u32 {
        match self {
            ExpenseCategory::OfficeSupplies => 5410,
            ExpenseCategory::Travel => 5800,
            ExpenseCategory::Meals => 5830,
            ExpenseCategory::Marketing => 6210,
            ExpenseCategory::Software => 5460,
            ExpenseCategory::Equipment => 5400,
            ExpenseCategory::Rent => 5010,
            ExpenseCategory::Utilities => 5020,
            ExpenseCategory::Phone => 6010,
            ExpenseCategory::Internet => 6030,
            ExpenseCategory::Insurance => 6310,
            ExpenseCategory::Consulting => 6550,
            ExpenseCategory::Legal => 6430,
            ExpenseCategory::Accounting => 6420,
            ExpenseCategory::BankFees => 6570,
            ExpenseCategory::Other => 6990,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ExpenseCategory::OfficeSupplies => "Office supplies",
            ExpenseCategory::Travel => "Travel",
            ExpenseCategory::Meals => "Meals & entertainment",
            ExpenseCategory::Marketing => "Marketing",
            ExpenseCategory::Software => "Software",
            ExpenseCategory::Equipment => "Equipment",
            ExpenseCategory::Rent => "Rent",
            ExpenseCategory::Utilities => "Utilities",
            ExpenseCategory::Phone => "Phone",
            ExpenseCategory::Internet => "Internet",
            ExpenseCategory::Insurance => "Insurance",
            ExpenseCategory::Consulting => "Consulting",
            ExpenseCategory::Legal => "Legal",
            ExpenseCategory::Accounting => "Accounting",
            ExpenseCategory::BankFees => "Bank fees",
            ExpenseCategory::Other => "Other",
        }
    }
}

/// Tax deductibility level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeductibilityLevel {
    FullyDeductible,
    PartiallyDeductible,
    NonDeductible,
}

/// A business expense with VAT and tax-deduction information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessExpense {
    pub expense_id: Uuid,
    pub description: String,
    pub category: ExpenseCategory,
    pub amount: Decimal,
    pub vat_amount: Decimal,
    pub vat_rate: Decimal,
    pub vat_status: VatStatus,
    pub net_amount: Decimal,
    pub business_percentage: Decimal,
    pub deductibility: DeductibilityLevel,
    pub supplier: Option<String>,
    pub receipt_reference: Option<String>,
    pub expense_date: NaiveDate,
    pub journal_entry_id: Option<Uuid>,
    pub is_archived: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl BusinessExpense {
    pub fn deductible_amount(&self) -> Decimal {
        match self.deductibility {
            DeductibilityLevel::FullyDeductible => {
                self.net_amount * (self.business_percentage / Decimal::ONE_HUNDRED)
            }
            DeductibilityLevel::PartiallyDeductible => {
                self.net_amount * (self.business_percentage / Decimal::ONE_HUNDRED) / Decimal::TWO
            }
            DeductibilityLevel::NonDeductible => Decimal::ZERO,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use accounting_core::Decimal;
    use chrono::NaiveDate;
    use uuid::Uuid;

    fn make_expense(deductibility: DeductibilityLevel, net: i64, pct: i64) -> BusinessExpense {
        BusinessExpense {
            expense_id: Uuid::new_v4(),
            description: "Test expense".into(),
            category: ExpenseCategory::OfficeSupplies,
            amount: Decimal::new(net + net / 4, 0),
            vat_amount: Decimal::new(net / 4, 0),
            vat_rate: Decimal::new(25, 2),
            vat_status: VatStatus::Standard,
            net_amount: Decimal::new(net, 0),
            business_percentage: Decimal::new(pct, 0),
            deductibility,
            supplier: None,
            receipt_reference: None,
            expense_date: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            journal_entry_id: None,
            is_archived: false,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    #[test]
    fn test_expense_category_bas_account_office_supplies() {
        assert_eq!(ExpenseCategory::OfficeSupplies.bas_account(), 5410);
    }

    #[test]
    fn test_expense_category_bas_account_travel() {
        assert_eq!(ExpenseCategory::Travel.bas_account(), 5800);
    }

    #[test]
    fn test_deductible_amount_fully_deductible_is_net() {
        let expense = make_expense(DeductibilityLevel::FullyDeductible, 100, 100);
        assert_eq!(expense.deductible_amount(), Decimal::new(100, 0));
    }

    #[test]
    fn test_deductible_amount_partially_deductible_is_half_net() {
        let expense = make_expense(DeductibilityLevel::PartiallyDeductible, 100, 100);
        assert_eq!(expense.deductible_amount(), Decimal::new(50, 0));
    }

    #[test]
    fn test_deductible_amount_non_deductible_is_zero() {
        let expense = make_expense(DeductibilityLevel::NonDeductible, 100, 100);
        assert_eq!(expense.deductible_amount(), Decimal::ZERO);
    }
}

/// Tax deduction derived from an expense
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpenseDeduction {
    pub expense_id: Uuid,
    pub deductible_amount: Decimal,
    pub deductibility: DeductibilityLevel,
    pub category: ExpenseCategory,
    pub tax_year: i32,
}
