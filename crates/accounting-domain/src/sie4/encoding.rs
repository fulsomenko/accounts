use oem_cp::code_table::{DECODING_TABLE_CP437, ENCODING_TABLE_CP437};

/// Encodes text as CP437; characters without a mapping become `?`.
pub fn to_cp437(text: &str) -> Vec<u8> {
    oem_cp::encode_string_lossy(text, &ENCODING_TABLE_CP437)
}

/// Decodes CP437 bytes to text.
pub fn from_cp437(bytes: &[u8]) -> String {
    oem_cp::decode_string_complete_table(bytes, &DECODING_TABLE_CP437)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_cp437_swedish_letters_map_to_pc8_bytes() {
        assert_eq!(
            to_cp437("åäöÅÄÖé"),
            vec![0x86, 0x84, 0x94, 0x8F, 0x8E, 0x99, 0x82]
        );
    }

    #[test]
    fn test_to_cp437_euro_sign_becomes_question_mark() {
        assert_eq!(to_cp437("€"), vec![0x3F]);
    }

    #[test]
    fn test_cp437_roundtrip_all_high_bytes() {
        for b in (0x20u8..=0xFF).filter(|b| *b != 0x7F) {
            assert_eq!(to_cp437(&from_cp437(&[b])), vec![b], "byte {b:#04x}");
        }
    }
}
