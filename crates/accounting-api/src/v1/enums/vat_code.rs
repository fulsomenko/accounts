use super::mirror_both;
use accounting_domain::moms::VatCode;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum VatCodeDto {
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

mirror_both!(
    VatCode,
    VatCodeDto {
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
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vat_code_dto_round_trips_every_variant() {
        for code in VatCode::ALL {
            let dto = VatCodeDto::from(code);
            assert_eq!(VatCode::from(dto), code);
            assert_eq!(
                serde_json::to_string(&dto).unwrap(),
                format!("\"{}\"", code.code())
            );
            let back: VatCodeDto =
                serde_json::from_str(&serde_json::to_string(&dto).unwrap()).unwrap();
            assert_eq!(back, dto);
        }
    }
}
