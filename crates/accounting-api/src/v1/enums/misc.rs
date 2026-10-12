use super::{mirror_both, mirror_out};
use accounting_domain::period::FiscalYearStatus;
use accounting_domain::reports::RrSection;
use accounting_domain::settings::VatPeriod;
use accounting_domain::AccountClass;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum VatPeriodDto {
    Monthly,
    Quarterly,
    Yearly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum FiscalYearStatusDto {
    Open,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum RrSectionDto {
    OperatingIncome,
    OperatingExpenses,
    FinancialItems,
    Appropriations,
    Tax,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum AccountClassDto {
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

mirror_both!(
    VatPeriod,
    VatPeriodDto {
        Monthly,
        Quarterly,
        Yearly
    }
);
mirror_both!(FiscalYearStatus, FiscalYearStatusDto { Open, Closed });
mirror_out!(
    RrSection,
    RrSectionDto {
        OperatingIncome,
        OperatingExpenses,
        FinancialItems,
        Appropriations,
        Tax
    }
);
mirror_out!(
    AccountClass,
    AccountClassDto {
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
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_period_and_status_mirrors_round_trip() {
        for p in [VatPeriod::Monthly, VatPeriod::Quarterly, VatPeriod::Yearly] {
            assert_eq!(VatPeriod::from(VatPeriodDto::from(p)), p);
            let want = serde_json::to_string(&p).unwrap();
            assert_eq!(serde_json::to_string(&VatPeriodDto::from(p)).unwrap(), want);
        }
        for s in [FiscalYearStatus::Open, FiscalYearStatus::Closed] {
            assert_eq!(FiscalYearStatus::from(FiscalYearStatusDto::from(s)), s);
        }
    }

    #[test]
    fn test_output_only_enums_serialize_like_the_domain() {
        let class = AccountClassDto::from(AccountClass::FinancialExpense);
        assert_eq!(
            serde_json::to_string(&class).unwrap(),
            "\"financial_expense\""
        );
        let section = RrSectionDto::from(RrSection::OperatingIncome);
        assert_eq!(
            serde_json::to_string(&section).unwrap(),
            "\"operating_income\""
        );
    }
}
