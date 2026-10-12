use accounting_core::Decimal;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::vat::VatStatus;

/// Income categories based on Swedish BAS chart of accounts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IncomeCategory {
    GoodsSweden,
    GoodsEu,
    GoodsExport,
    ServicesSweden,
    ServicesEu,
    ServicesExport,
    Consulting,
    SoftwareLicense,
    Subscription,
    OtherRevenue,
}

impl IncomeCategory {
    /// Swedish BAS account number for this category
    pub fn bas_account(&self) -> u32 {
        match self {
            IncomeCategory::GoodsSweden => 3001,
            IncomeCategory::GoodsEu => 3002,
            IncomeCategory::GoodsExport => 3003,
            IncomeCategory::ServicesSweden => 3040,
            IncomeCategory::ServicesEu => 3041,
            IncomeCategory::ServicesExport => 3042,
            IncomeCategory::Consulting => 3041,
            IncomeCategory::SoftwareLicense => 3040,
            IncomeCategory::Subscription => 3040,
            IncomeCategory::OtherRevenue => 3990,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            IncomeCategory::GoodsSweden => "Sale of goods (Sweden)",
            IncomeCategory::GoodsEu => "Sale of goods (EU)",
            IncomeCategory::GoodsExport => "Sale of goods (Export)",
            IncomeCategory::ServicesSweden => "Services (Sweden)",
            IncomeCategory::ServicesEu => "Services (EU)",
            IncomeCategory::ServicesExport => "Services (Export)",
            IncomeCategory::Consulting => "Consulting services",
            IncomeCategory::SoftwareLicense => "Software licensing",
            IncomeCategory::Subscription => "Subscription revenue",
            IncomeCategory::OtherRevenue => "Other revenue",
        }
    }
}

/// An income / revenue entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncomeEntry {
    pub income_id: Uuid,
    pub description: String,
    pub category: IncomeCategory,
    pub amount: Decimal,
    pub vat_amount: Decimal,
    pub vat_rate: Decimal,
    pub vat_status: VatStatus,
    pub net_amount: Decimal,
    pub customer: Option<String>,
    pub invoice_reference: Option<String>,
    pub income_date: NaiveDate,
    pub payment_date: Option<NaiveDate>,
    pub journal_entry_id: Option<Uuid>,
    pub is_archived: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_income_category_bas_account_goods_sweden() {
        assert_eq!(IncomeCategory::GoodsSweden.bas_account(), 3001);
    }

    #[test]
    fn test_income_category_label_is_non_empty_for_all_variants() {
        let variants = [
            IncomeCategory::GoodsSweden,
            IncomeCategory::GoodsEu,
            IncomeCategory::GoodsExport,
            IncomeCategory::ServicesSweden,
            IncomeCategory::ServicesEu,
            IncomeCategory::ServicesExport,
            IncomeCategory::Consulting,
            IncomeCategory::SoftwareLicense,
            IncomeCategory::Subscription,
            IncomeCategory::OtherRevenue,
        ];
        for variant in &variants {
            assert!(
                !variant.label().is_empty(),
                "{:?} label should not be empty",
                variant
            );
        }
    }
}

/// Summary of income for a period
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncomeSummary {
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub total_gross: Decimal,
    pub total_vat: Decimal,
    pub total_net: Decimal,
    pub by_category: Vec<IncomeCategorySummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncomeCategorySummary {
    pub category: IncomeCategory,
    pub gross_amount: Decimal,
    pub vat_amount: Decimal,
    pub net_amount: Decimal,
    pub entry_count: u32,
}
