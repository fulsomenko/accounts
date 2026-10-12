use super::MomsRuta;

/// Skatteverket's box text for the momsdeklaration form.
pub fn moms_ruta_label(r: MomsRuta) -> &'static str {
    match r {
        MomsRuta::R05 => "Momspliktig försäljning som inte ingår i fält 06, 07 eller 08",
        MomsRuta::R06 => "Momspliktiga uttag",
        MomsRuta::R07 => "Beskattningsunderlag vid vinstmarginalbeskattning",
        MomsRuta::R08 => "Hyresinkomster vid frivillig beskattning",
        MomsRuta::R10 => "Utgående moms 25 %",
        MomsRuta::R11 => "Utgående moms 12 %",
        MomsRuta::R12 => "Utgående moms 6 %",
        MomsRuta::R20 => "Inköp av varor från annat EU-land",
        MomsRuta::R21 => "Inköp av tjänster från annat EU-land, enligt huvudregeln",
        MomsRuta::R22 => "Inköp av tjänster från land utanför EU",
        MomsRuta::R23 => "Inköp av varor i Sverige som köparen är betalningsskyldig för",
        MomsRuta::R24 => "Övriga inköp av tjänster i Sverige som köparen är betalningsskyldig för",
        MomsRuta::R30 => "Utgående moms 25 %",
        MomsRuta::R31 => "Utgående moms 12 %",
        MomsRuta::R32 => "Utgående moms 6 %",
        MomsRuta::R35 => "Försäljning av varor till annat EU-land",
        MomsRuta::R36 => "Försäljning av varor utanför EU",
        MomsRuta::R37 => "Mellanmans inköp av varor vid trepartshandel",
        MomsRuta::R38 => "Mellanmans försäljning av varor vid trepartshandel",
        MomsRuta::R39 => "Försäljning av tjänster till beskattningsbar person i annat EU-land, enligt huvudregeln",
        MomsRuta::R40 => "Övrig försäljning av tjänster som tillhandahållits utomlands",
        MomsRuta::R41 => "Försäljning när köparen är betalningsskyldig i Sverige",
        MomsRuta::R42 => "Övrig försäljning med mera",
        MomsRuta::R48 => "Ingående moms att dra av",
        MomsRuta::R49 => "Moms att betala eller få tillbaka",
        MomsRuta::R50 => "Beskattningsunderlag vid import",
        MomsRuta::R60 => "Utgående moms 25 %",
        MomsRuta::R61 => "Utgående moms 12 %",
        MomsRuta::R62 => "Utgående moms 6 %",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_moms_ruta_label_covers_all_29_boxes() {
        for ruta in MomsRuta::ALL {
            let label = moms_ruta_label(ruta);
            assert!(!label.is_empty(), "box {ruta} has no label");
            assert!(!label.contains("skattskyldig"), "box {ruta}: {label}");
        }
        let outgoing = moms_ruta_label(MomsRuta::R10);
        assert_eq!(moms_ruta_label(MomsRuta::R30), outgoing);
        assert_eq!(moms_ruta_label(MomsRuta::R60), outgoing);
        assert_eq!(
            moms_ruta_label(MomsRuta::R49),
            "Moms att betala eller få tillbaka"
        );
    }
}
