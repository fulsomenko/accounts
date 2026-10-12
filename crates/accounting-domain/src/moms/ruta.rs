use accounting_core::AccountingError;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Moms box (ruta) from the Swedish VAT declaration (Skatteverket SKV 4700).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
#[repr(u8)]
pub enum MomsRuta {
    R05 = 5,
    R06 = 6,
    R07 = 7,
    R08 = 8,
    R10 = 10,
    R11 = 11,
    R12 = 12,
    R20 = 20,
    R21 = 21,
    R22 = 22,
    R23 = 23,
    R24 = 24,
    R30 = 30,
    R31 = 31,
    R32 = 32,
    R35 = 35,
    R36 = 36,
    R37 = 37,
    R38 = 38,
    R39 = 39,
    R40 = 40,
    R41 = 41,
    R42 = 42,
    R48 = 48,
    R49 = 49,
    R50 = 50,
    R60 = 60,
    R61 = 61,
    R62 = 62,
}

impl MomsRuta {
    pub const ALL: [MomsRuta; 29] = [
        MomsRuta::R05,
        MomsRuta::R06,
        MomsRuta::R07,
        MomsRuta::R08,
        MomsRuta::R10,
        MomsRuta::R11,
        MomsRuta::R12,
        MomsRuta::R20,
        MomsRuta::R21,
        MomsRuta::R22,
        MomsRuta::R23,
        MomsRuta::R24,
        MomsRuta::R30,
        MomsRuta::R31,
        MomsRuta::R32,
        MomsRuta::R35,
        MomsRuta::R36,
        MomsRuta::R37,
        MomsRuta::R38,
        MomsRuta::R39,
        MomsRuta::R40,
        MomsRuta::R41,
        MomsRuta::R42,
        MomsRuta::R48,
        MomsRuta::R49,
        MomsRuta::R50,
        MomsRuta::R60,
        MomsRuta::R61,
        MomsRuta::R62,
    ];

    pub const fn code(self) -> u8 {
        self as u8
    }

    pub fn from_code(code: u8) -> Option<MomsRuta> {
        Self::ALL.iter().find(|r| r.code() == code).copied()
    }

    pub fn is_vat_amount_box(self) -> bool {
        matches!(self.code(), 10 | 11 | 12 | 30 | 31 | 32 | 48 | 60 | 61 | 62)
    }
}

impl TryFrom<u8> for MomsRuta {
    type Error = accounting_core::AccountingError;

    fn try_from(value: u8) -> accounting_core::AccountingResult<Self> {
        Self::from_code(value).ok_or(AccountingError::InvalidInput {
            message: format!("invalid moms ruta code: {}", value),
        })
    }
}

impl From<MomsRuta> for u8 {
    fn from(r: MomsRuta) -> Self {
        r.code()
    }
}

impl fmt::Display for MomsRuta {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}", self.code())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_moms_ruta_all_has_29_ascending_unique_codes() {
        assert_eq!(MomsRuta::ALL.len(), 29);

        let expected = [
            5, 6, 7, 8, 10, 11, 12, 20, 21, 22, 23, 24, 30, 31, 32, 35, 36, 37, 38, 39, 40, 41, 42,
            48, 49, 50, 60, 61, 62,
        ];
        let actual: Vec<u8> = MomsRuta::ALL.iter().map(|r| r.code()).collect();
        assert_eq!(actual, expected);

        for i in 0..MomsRuta::ALL.len() - 1 {
            assert!(
                MomsRuta::ALL[i].code() < MomsRuta::ALL[i + 1].code(),
                "codes must be strictly ascending"
            );
        }
    }

    #[test]
    fn test_moms_ruta_from_code_roundtrip_and_unknown() {
        for ruta in &MomsRuta::ALL {
            assert_eq!(MomsRuta::from_code(ruta.code()), Some(*ruta));
        }

        assert_eq!(MomsRuta::from_code(9), None);
        assert_eq!(MomsRuta::from_code(0), None);
        assert_eq!(MomsRuta::from_code(63), None);
        assert_eq!(MomsRuta::from_code(49), Some(MomsRuta::R49));
    }

    #[test]
    fn test_moms_ruta_vat_amount_boxes() {
        let vat_amount_boxes = vec![10, 11, 12, 30, 31, 32, 48, 60, 61, 62];
        for code in 0..=255u8 {
            if let Some(ruta) = MomsRuta::from_code(code) {
                let is_vat = ruta.is_vat_amount_box();
                let expected = vat_amount_boxes.contains(&code);
                assert_eq!(
                    is_vat, expected,
                    "ruta code {} should be vat_amount_box = {}",
                    code, expected
                );
            }
        }
    }

    #[test]
    fn test_moms_ruta_display_two_digits() {
        assert_eq!(MomsRuta::R05.to_string(), "05");
        assert_eq!(MomsRuta::R49.to_string(), "49");
        assert_eq!(MomsRuta::R62.to_string(), "62");
    }
}
