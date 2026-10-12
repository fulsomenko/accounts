use super::mirror_both;
use accounting_domain::moms::MomsRuta;
use serde::{Deserialize, Serialize};

/// Serialised as the two-digit box code, matching `MomsRuta`'s Display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum MomsRutaDto {
    #[serde(rename = "05")]
    R05,
    #[serde(rename = "06")]
    R06,
    #[serde(rename = "07")]
    R07,
    #[serde(rename = "08")]
    R08,
    #[serde(rename = "10")]
    R10,
    #[serde(rename = "11")]
    R11,
    #[serde(rename = "12")]
    R12,
    #[serde(rename = "20")]
    R20,
    #[serde(rename = "21")]
    R21,
    #[serde(rename = "22")]
    R22,
    #[serde(rename = "23")]
    R23,
    #[serde(rename = "24")]
    R24,
    #[serde(rename = "30")]
    R30,
    #[serde(rename = "31")]
    R31,
    #[serde(rename = "32")]
    R32,
    #[serde(rename = "35")]
    R35,
    #[serde(rename = "36")]
    R36,
    #[serde(rename = "37")]
    R37,
    #[serde(rename = "38")]
    R38,
    #[serde(rename = "39")]
    R39,
    #[serde(rename = "40")]
    R40,
    #[serde(rename = "41")]
    R41,
    #[serde(rename = "42")]
    R42,
    #[serde(rename = "48")]
    R48,
    #[serde(rename = "49")]
    R49,
    #[serde(rename = "50")]
    R50,
    #[serde(rename = "60")]
    R60,
    #[serde(rename = "61")]
    R61,
    #[serde(rename = "62")]
    R62,
}

mirror_both!(
    MomsRuta,
    MomsRutaDto {
        R05,
        R06,
        R07,
        R08,
        R10,
        R11,
        R12,
        R20,
        R21,
        R22,
        R23,
        R24,
        R30,
        R31,
        R32,
        R35,
        R36,
        R37,
        R38,
        R39,
        R40,
        R41,
        R42,
        R48,
        R49,
        R50,
        R60,
        R61,
        R62,
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_moms_ruta_dto_serializes_as_box_code_for_every_variant() {
        assert_eq!(MomsRuta::ALL.len(), 29);
        for ruta in MomsRuta::ALL {
            let dto = MomsRutaDto::from(ruta);
            let json = serde_json::to_string(&dto).unwrap();
            assert_eq!(json, format!("\"{ruta}\""));
            assert_eq!(
                MomsRuta::from(serde_json::from_str::<MomsRutaDto>(&json).unwrap()),
                ruta
            );
        }
    }
}
