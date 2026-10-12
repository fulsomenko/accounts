use accounting_domain::VatCode;

pub(crate) const VAT_CODE_CYCLE: [Option<VatCode>; 17] = [
    None,
    Some(VatCode::Out25),
    Some(VatCode::Out12),
    Some(VatCode::Out6),
    Some(VatCode::In),
    Some(VatCode::RcEuGoods),
    Some(VatCode::RcEuServices),
    Some(VatCode::RcServicesOutsideEu),
    Some(VatCode::RcDomestic),
    Some(VatCode::Import),
    Some(VatCode::SaleEuGoods),
    Some(VatCode::SaleEuServices),
    Some(VatCode::SaleExport),
    Some(VatCode::SaleServicesOutsideEu),
    Some(VatCode::SaleRcDomestic),
    Some(VatCode::SaleExempt),
    Some(VatCode::None),
];

pub(crate) fn next_vat_code(current: Option<VatCode>) -> Option<VatCode> {
    let at = VAT_CODE_CYCLE
        .iter()
        .position(|c| *c == current)
        .unwrap_or(0);
    VAT_CODE_CYCLE[(at + 1) % VAT_CODE_CYCLE.len()]
}

pub(crate) fn vat_code_label(code: Option<VatCode>) -> &'static str {
    let Some(code) = code else {
        return "-";
    };
    match code {
        VatCode::None => "0",
        VatCode::Out25 => "U25",
        VatCode::Out12 => "U12",
        VatCode::Out6 => "U6",
        VatCode::In => "IN",
        VatCode::RcEuGoods => "RC-EV",
        VatCode::RcEuServices => "RC-ET",
        VatCode::RcServicesOutsideEu => "RC-TL",
        VatCode::RcDomestic => "RC-SE",
        VatCode::Import => "IMP",
        VatCode::SaleEuGoods => "EU-V",
        VatCode::SaleEuServices => "EU-T",
        VatCode::SaleExport => "EXP",
        VatCode::SaleServicesOutsideEu => "TL-T",
        VatCode::SaleRcDomestic => "RC-F",
        VatCode::SaleExempt => "FRI",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_next_vat_code_visits_every_code_and_wraps() {
        let mut seen = HashSet::new();
        let mut code = None;
        for _ in 0..VAT_CODE_CYCLE.len() {
            assert!(seen.insert(code), "{code:?} visited twice");
            code = next_vat_code(code);
        }
        assert_eq!(code, None);
        assert_eq!(seen.len(), 17);
        assert!(VatCode::ALL.iter().all(|c| seen.contains(&Some(*c))));
    }

    #[test]
    fn test_vat_code_label_is_unique_per_code() {
        let labels: HashSet<&str> = VAT_CODE_CYCLE.iter().map(|c| vat_code_label(*c)).collect();
        assert_eq!(labels.len(), VAT_CODE_CYCLE.len());
    }

    #[test]
    fn test_vat_code_label_names_common_codes() {
        assert_eq!(vat_code_label(Some(VatCode::Out25)), "U25");
        assert_eq!(vat_code_label(Some(VatCode::In)), "IN");
    }
}
