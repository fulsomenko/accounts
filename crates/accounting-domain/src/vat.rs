use accounting_core::Decimal;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// VAT status for a transaction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VatStatus {
    Standard,
    Reduced,
    Exempt,
    ReverseCharge,
}

/// VAT jurisdiction categories
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VatJurisdiction {
    SE,
    EU,
    NonEu,
}

/// Swedish VAT codes for reporting to Skatteverket
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SwedishVatCode {
    Vat0,   // 00
    Vat6,   // 06
    Vat12,  // 12
    Vat25,  // 25
    Eu,     // EU
    Export, // EX
}

impl SwedishVatCode {
    pub fn code(&self) -> &'static str {
        match self {
            SwedishVatCode::Vat0 => "00",
            SwedishVatCode::Vat6 => "06",
            SwedishVatCode::Vat12 => "12",
            SwedishVatCode::Vat25 => "25",
            SwedishVatCode::Eu => "EU",
            SwedishVatCode::Export => "EX",
        }
    }

    pub fn rate(&self) -> Decimal {
        match self {
            SwedishVatCode::Vat0 => Decimal::ZERO,
            SwedishVatCode::Vat6 => Decimal::new(6, 2),
            SwedishVatCode::Vat12 => Decimal::new(12, 2),
            SwedishVatCode::Vat25 => Decimal::new(25, 2),
            SwedishVatCode::Eu => Decimal::ZERO,
            SwedishVatCode::Export => Decimal::ZERO,
        }
    }
}

/// Product type for VAT determination
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VatProductType {
    DigitalGoods,
    Services,
    PhysicalGoods,
}

/// A VAT-relevant transaction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VatTransaction {
    pub transaction_id: Uuid,
    pub journal_entry_id: Uuid,
    pub account_number: u32,
    pub transaction_date: NaiveDate,
    pub jurisdiction: VatJurisdiction,
    pub country_code: Option<String>,
    pub product_type: VatProductType,
    pub vat_code: SwedishVatCode,
    pub vat_status: VatStatus,
    pub gross_amount: Decimal,
    pub vat_amount: Decimal,
    pub net_amount: Decimal,
    pub vat_rate: Decimal,
    pub created_at: DateTime<Utc>,
}

impl VatTransaction {
    /// Calculate VAT amount given a gross amount and rate (e.g., rate = 0.25 for 25%)
    pub fn vat_from_gross(gross: Decimal, rate: Decimal) -> Decimal {
        gross * rate / (Decimal::ONE + rate)
    }

    /// Calculate VAT amount given a net amount and rate
    pub fn vat_from_net(net: Decimal, rate: Decimal) -> Decimal {
        net * rate
    }
}

/// VAT report summary for a period
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VatPeriodReport {
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub output_vat_25: Decimal,
    pub output_vat_12: Decimal,
    pub output_vat_6: Decimal,
    pub input_vat: Decimal,
    pub net_vat_payable: Decimal,
    pub eu_sales: Decimal,
    pub export_sales: Decimal,
    pub generated_at: DateTime<Utc>,
}

impl VatPeriodReport {
    pub fn total_output_vat(&self) -> Decimal {
        self.output_vat_25 + self.output_vat_12 + self.output_vat_6
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn test_swedish_vat_code_25_returns_correct_code_and_rate() {
        let code = SwedishVatCode::Vat25;
        assert_eq!(code.code(), "25");
        assert_eq!(code.rate(), Decimal::new(25, 2)); // 0.25
    }

    #[test]
    fn test_vat_transaction_vat_from_gross_25pct() {
        // gross=125, rate=0.25 → vat = 125 * 0.25 / 1.25 = 25
        let gross = Decimal::new(125, 0);
        let rate = Decimal::new(25, 2); // 0.25
        let vat = VatTransaction::vat_from_gross(gross, rate);
        assert_eq!(vat, Decimal::new(25, 0));
    }

    #[test]
    fn test_vat_transaction_vat_from_net_25pct() {
        // net=100, rate=0.25 → vat = 100 * 0.25 = 25
        let net = Decimal::new(100, 0);
        let rate = Decimal::new(25, 2); // 0.25
        let vat = VatTransaction::vat_from_net(net, rate);
        assert_eq!(vat, Decimal::new(25, 0));
    }

    #[test]
    fn test_vat_period_report_total_output_vat_sums_three_rates() {
        let report = VatPeriodReport {
            period_start: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            period_end: NaiveDate::from_ymd_opt(2024, 3, 31).unwrap(),
            output_vat_25: Decimal::new(100, 0),
            output_vat_12: Decimal::new(50, 0),
            output_vat_6: Decimal::new(25, 0),
            input_vat: Decimal::new(30, 0),
            net_vat_payable: Decimal::new(145, 0),
            eu_sales: Decimal::ZERO,
            export_sales: Decimal::ZERO,
            generated_at: Utc::now(),
        };
        assert_eq!(report.total_output_vat(), Decimal::new(175, 0));
    }
}
