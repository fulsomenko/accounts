use super::ruta::MomsRuta;
use accounting_core::AccountingError;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// VAT code for line-item classification on journal entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VatCode {
    None,
    Out25,
    Out12,
    Out6,
    In,
    RcEuGoods,
    RcEuServices,
    RcServicesOutsideEu,
    RcDomestic,
    Import,
    SaleEuGoods,
    SaleEuServices,
    SaleExport,
    SaleServicesOutsideEu,
    SaleRcDomestic,
    SaleExempt,
}

impl VatCode {
    pub const ALL: [VatCode; 16] = [
        VatCode::None,
        VatCode::Out25,
        VatCode::Out12,
        VatCode::Out6,
        VatCode::In,
        VatCode::RcEuGoods,
        VatCode::RcEuServices,
        VatCode::RcServicesOutsideEu,
        VatCode::RcDomestic,
        VatCode::Import,
        VatCode::SaleEuGoods,
        VatCode::SaleEuServices,
        VatCode::SaleExport,
        VatCode::SaleServicesOutsideEu,
        VatCode::SaleRcDomestic,
        VatCode::SaleExempt,
    ];

    pub const fn code(self) -> &'static str {
        match self {
            VatCode::None => "none",
            VatCode::Out25 => "out25",
            VatCode::Out12 => "out12",
            VatCode::Out6 => "out6",
            VatCode::In => "in",
            VatCode::RcEuGoods => "rc_eu_goods",
            VatCode::RcEuServices => "rc_eu_services",
            VatCode::RcServicesOutsideEu => "rc_services_outside_eu",
            VatCode::RcDomestic => "rc_domestic",
            VatCode::Import => "import",
            VatCode::SaleEuGoods => "sale_eu_goods",
            VatCode::SaleEuServices => "sale_eu_services",
            VatCode::SaleExport => "sale_export",
            VatCode::SaleServicesOutsideEu => "sale_services_outside_eu",
            VatCode::SaleRcDomestic => "sale_rc_domestic",
            VatCode::SaleExempt => "sale_exempt",
        }
    }

    pub fn base_box(self) -> Option<MomsRuta> {
        match self {
            VatCode::None => None,
            VatCode::Out25 => Some(MomsRuta::R05),
            VatCode::Out12 => Some(MomsRuta::R05),
            VatCode::Out6 => Some(MomsRuta::R05),
            VatCode::In => None,
            VatCode::RcEuGoods => Some(MomsRuta::R20),
            VatCode::RcEuServices => Some(MomsRuta::R21),
            VatCode::RcServicesOutsideEu => Some(MomsRuta::R22),
            VatCode::RcDomestic => Some(MomsRuta::R24),
            VatCode::Import => Some(MomsRuta::R50),
            VatCode::SaleEuGoods => Some(MomsRuta::R35),
            VatCode::SaleEuServices => Some(MomsRuta::R39),
            VatCode::SaleExport => Some(MomsRuta::R36),
            VatCode::SaleServicesOutsideEu => Some(MomsRuta::R40),
            VatCode::SaleRcDomestic => Some(MomsRuta::R41),
            VatCode::SaleExempt => Some(MomsRuta::R42),
        }
    }

    pub fn vat_box(self) -> Option<MomsRuta> {
        match self {
            VatCode::None => None,
            VatCode::Out25 => Some(MomsRuta::R10),
            VatCode::Out12 => Some(MomsRuta::R11),
            VatCode::Out6 => Some(MomsRuta::R12),
            VatCode::In => Some(MomsRuta::R48),
            VatCode::RcEuGoods => None,
            VatCode::RcEuServices => None,
            VatCode::RcServicesOutsideEu => None,
            VatCode::RcDomestic => None,
            VatCode::Import => None,
            VatCode::SaleEuGoods => None,
            VatCode::SaleEuServices => None,
            VatCode::SaleExport => None,
            VatCode::SaleServicesOutsideEu => None,
            VatCode::SaleRcDomestic => None,
            VatCode::SaleExempt => None,
        }
    }
}

impl FromStr for VatCode {
    type Err = AccountingError;

    fn from_str(s: &str) -> accounting_core::AccountingResult<Self> {
        match s {
            "none" => Ok(VatCode::None),
            "out25" => Ok(VatCode::Out25),
            "out12" => Ok(VatCode::Out12),
            "out6" => Ok(VatCode::Out6),
            "in" => Ok(VatCode::In),
            "rc_eu_goods" => Ok(VatCode::RcEuGoods),
            "rc_eu_services" => Ok(VatCode::RcEuServices),
            "rc_services_outside_eu" => Ok(VatCode::RcServicesOutsideEu),
            "rc_domestic" => Ok(VatCode::RcDomestic),
            "import" => Ok(VatCode::Import),
            "sale_eu_goods" => Ok(VatCode::SaleEuGoods),
            "sale_eu_services" => Ok(VatCode::SaleEuServices),
            "sale_export" => Ok(VatCode::SaleExport),
            "sale_services_outside_eu" => Ok(VatCode::SaleServicesOutsideEu),
            "sale_rc_domestic" => Ok(VatCode::SaleRcDomestic),
            "sale_exempt" => Ok(VatCode::SaleExempt),
            _ => Err(AccountingError::InvalidInput {
                message: format!("invalid VAT code: {}", s),
            }),
        }
    }
}

impl fmt::Display for VatCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.code())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vat_code_box_mapping_table() {
        assert_eq!(VatCode::None.base_box(), None);
        assert_eq!(VatCode::None.vat_box(), None);

        assert_eq!(VatCode::Out25.base_box(), Some(MomsRuta::R05));
        assert_eq!(VatCode::Out25.vat_box(), Some(MomsRuta::R10));

        assert_eq!(VatCode::Out12.base_box(), Some(MomsRuta::R05));
        assert_eq!(VatCode::Out12.vat_box(), Some(MomsRuta::R11));

        assert_eq!(VatCode::Out6.base_box(), Some(MomsRuta::R05));
        assert_eq!(VatCode::Out6.vat_box(), Some(MomsRuta::R12));

        assert_eq!(VatCode::In.base_box(), None);
        assert_eq!(VatCode::In.vat_box(), Some(MomsRuta::R48));

        assert_eq!(VatCode::RcEuGoods.base_box(), Some(MomsRuta::R20));
        assert_eq!(VatCode::RcEuGoods.vat_box(), None);

        assert_eq!(VatCode::RcEuServices.base_box(), Some(MomsRuta::R21));
        assert_eq!(VatCode::RcEuServices.vat_box(), None);

        assert_eq!(VatCode::RcServicesOutsideEu.base_box(), Some(MomsRuta::R22));
        assert_eq!(VatCode::RcServicesOutsideEu.vat_box(), None);

        assert_eq!(VatCode::RcDomestic.base_box(), Some(MomsRuta::R24));
        assert_eq!(VatCode::RcDomestic.vat_box(), None);

        assert_eq!(VatCode::Import.base_box(), Some(MomsRuta::R50));
        assert_eq!(VatCode::Import.vat_box(), None);

        assert_eq!(VatCode::SaleEuGoods.base_box(), Some(MomsRuta::R35));
        assert_eq!(VatCode::SaleEuGoods.vat_box(), None);

        assert_eq!(VatCode::SaleEuServices.base_box(), Some(MomsRuta::R39));
        assert_eq!(VatCode::SaleEuServices.vat_box(), None);

        assert_eq!(VatCode::SaleExport.base_box(), Some(MomsRuta::R36));
        assert_eq!(VatCode::SaleExport.vat_box(), None);

        assert_eq!(
            VatCode::SaleServicesOutsideEu.base_box(),
            Some(MomsRuta::R40)
        );
        assert_eq!(VatCode::SaleServicesOutsideEu.vat_box(), None);

        assert_eq!(VatCode::SaleRcDomestic.base_box(), Some(MomsRuta::R41));
        assert_eq!(VatCode::SaleRcDomestic.vat_box(), None);

        assert_eq!(VatCode::SaleExempt.base_box(), Some(MomsRuta::R42));
        assert_eq!(VatCode::SaleExempt.vat_box(), None);
    }

    #[test]
    fn test_vat_code_base_boxes_are_never_vat_amount_boxes() {
        for code in VatCode::ALL.iter() {
            if let Some(base) = code.base_box() {
                assert!(
                    !base.is_vat_amount_box(),
                    "base_box of {:?} should not be vat_amount_box",
                    code
                );
            }
            if let Some(vat) = code.vat_box() {
                assert!(
                    vat.is_vat_amount_box(),
                    "vat_box of {:?} should be vat_amount_box",
                    code
                );
            }
        }
    }

    #[test]
    fn test_unreachable_base_boxes_are_exactly_06_07_08_23_37_38() {
        let non_vat_amount = [
            5, 6, 7, 8, 20, 21, 22, 23, 24, 35, 36, 37, 38, 39, 40, 41, 42, 50,
        ];
        let base_boxes: std::collections::HashSet<u8> = VatCode::ALL
            .iter()
            .filter_map(|c| c.base_box())
            .map(|r| r.code())
            .collect();

        let unreachable: std::collections::HashSet<u8> = non_vat_amount
            .iter()
            .filter(|b| !base_boxes.contains(b))
            .copied()
            .collect();

        let expected: std::collections::HashSet<u8> =
            [6, 7, 8, 23, 37, 38].iter().copied().collect();
        assert_eq!(unreachable, expected);
    }

    #[test]
    fn test_vat_code_serde_and_from_str_agree_with_code() {
        for code in VatCode::ALL.iter() {
            let json = serde_json::to_string(code).unwrap();
            let expected_json = format!("\"{}\"", code.code());
            assert_eq!(
                json, expected_json,
                "serde and code() should agree for {:?}",
                code
            );

            let parsed: VatCode = code.code().parse().unwrap();
            assert_eq!(
                parsed, *code,
                "code().parse() should roundtrip for {:?}",
                code
            );
        }
    }
}
