use accounting_core::Decimal;

use crate::vat::{SwedishVatCode, VatJurisdiction, VatProductType, VatStatus};

/// Pure VAT calculation service
pub struct VatCalculator;

impl VatCalculator {
    /// Determine the applicable VAT code for a transaction
    pub fn determine_vat_code(
        jurisdiction: VatJurisdiction,
        product_type: VatProductType,
        vat_status: VatStatus,
    ) -> SwedishVatCode {
        match (jurisdiction, vat_status) {
            (_, VatStatus::Exempt) => SwedishVatCode::Vat0,
            (_, VatStatus::ReverseCharge) => SwedishVatCode::Vat0,
            (VatJurisdiction::EU, _) => SwedishVatCode::Eu,
            (VatJurisdiction::NonEu, _) => SwedishVatCode::Export,
            (VatJurisdiction::SE, _) => match product_type {
                VatProductType::DigitalGoods => SwedishVatCode::Vat25,
                VatProductType::Services => SwedishVatCode::Vat25,
                VatProductType::PhysicalGoods => SwedishVatCode::Vat25,
            },
        }
    }

    /// Calculate VAT amount from gross (inclusive of VAT)
    pub fn vat_from_gross(gross: Decimal, rate_percent: Decimal) -> Decimal {
        let rate = rate_percent / Decimal::ONE_HUNDRED;
        gross * rate / (Decimal::ONE + rate)
    }

    /// Calculate VAT amount from net (exclusive of VAT)
    pub fn vat_from_net(net: Decimal, rate_percent: Decimal) -> Decimal {
        net * rate_percent / Decimal::ONE_HUNDRED
    }

    /// Calculate net from gross
    pub fn net_from_gross(gross: Decimal, rate_percent: Decimal) -> Decimal {
        gross - Self::vat_from_gross(gross, rate_percent)
    }

    /// Format a VAT amount for display
    pub fn format_vat_summary(code: SwedishVatCode, amount: Decimal) -> String {
        format!("VAT {} ({}%): {:.2} SEK", code.code(), code.rate(), amount)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_determine_vat_code_eu_returns_eu_code() {
        let code = VatCalculator::determine_vat_code(
            VatJurisdiction::EU,
            VatProductType::Services,
            VatStatus::Standard,
        );
        assert_eq!(code, SwedishVatCode::Eu);
    }

    #[test]
    fn test_determine_vat_code_non_eu_returns_export_code() {
        let code = VatCalculator::determine_vat_code(
            VatJurisdiction::NonEu,
            VatProductType::PhysicalGoods,
            VatStatus::Standard,
        );
        assert_eq!(code, SwedishVatCode::Export);
    }

    #[test]
    fn test_determine_vat_code_se_standard_returns_vat25() {
        let code = VatCalculator::determine_vat_code(
            VatJurisdiction::SE,
            VatProductType::Services,
            VatStatus::Standard,
        );
        assert_eq!(code, SwedishVatCode::Vat25);
    }

    #[test]
    fn test_determine_vat_code_exempt_returns_vat0() {
        let code = VatCalculator::determine_vat_code(
            VatJurisdiction::SE,
            VatProductType::Services,
            VatStatus::Exempt,
        );
        assert_eq!(code, SwedishVatCode::Vat0);
    }

    #[test]
    fn test_vat_from_gross_25pct_correct() {
        // gross=125, rate_percent=25 → vat = 125 * 0.25 / 1.25 = 25
        let vat = VatCalculator::vat_from_gross(Decimal::new(125, 0), Decimal::new(25, 0));
        assert_eq!(vat, Decimal::new(25, 0));
    }

    #[test]
    fn test_vat_from_net_25pct_correct() {
        // net=100, rate_percent=25 → vat = 100 * 25 / 100 = 25
        let vat = VatCalculator::vat_from_net(Decimal::new(100, 0), Decimal::new(25, 0));
        assert_eq!(vat, Decimal::new(25, 0));
    }

    #[test]
    fn test_net_from_gross_25pct_correct() {
        // gross=125, rate_percent=25 → net = 125 - 25 = 100
        let net = VatCalculator::net_from_gross(Decimal::new(125, 0), Decimal::new(25, 0));
        assert_eq!(net, Decimal::new(100, 0));
    }
}
