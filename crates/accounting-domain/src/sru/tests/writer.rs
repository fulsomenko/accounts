use super::fixture::{d, worked_ink2, worked_ink2r, worked_ink2s, year_2025};
use crate::org_number::OrgNumber;
use crate::sru::{
    write_blanketter, write_info, Blankett, BlankettKind, BlankettPeriod, FieldValues, InfoSru,
    SruError, SruSender,
};
use chrono::NaiveDateTime;

fn created() -> NaiveDateTime {
    d(2026, 3, 1).and_hms_opt(10, 15, 0).unwrap()
}

fn org() -> OrgNumber {
    OrgNumber::parse("556000-0100").unwrap()
}

fn sender(name: &str, postnr: &str) -> SruSender {
    SruSender {
        org_number: org(),
        name: name.into(),
        postnr: postnr.into(),
        postort: "SKATTSTAD".into(),
        adress: None,
        kontakt: None,
        email: None,
        telefon: None,
    }
}

fn info(name: &str, postnr: &str) -> InfoSru {
    InfoSru {
        created: created(),
        program: "accounting 0.0.0-test".into(),
        sender: sender(name, postnr),
    }
}

fn block(kind: BlankettKind, name: &str, values: FieldValues) -> Blankett {
    Blankett {
        kind,
        period: BlankettPeriod::from_year_end(year_2025().end()),
        org_number: org(),
        name: name.into(),
        created: created(),
        values,
    }
}

fn worked_blocks(name: &str) -> Vec<Blankett> {
    vec![
        block(BlankettKind::Ink2, name, worked_ink2()),
        block(BlankettKind::Ink2R, name, worked_ink2r()),
        block(BlankettKind::Ink2S, name, worked_ink2s()),
    ]
}

fn crlf(text: &str) -> Vec<u8> {
    text.replace('\n', "\r\n").into_bytes()
}

const BLANKETTER: &str = "\
#BLANKETT INK2-2025P4
#IDENTITET 165560000100 20260301 101500
#UPPGIFT 7011 20250101
#UPPGIFT 7012 20251231
#UPPGIFT 7104 8800
#BLANKETTSLUT
#BLANKETT INK2R-2025P4
#IDENTITET 165560000100 20260301 101500
#NAMN Exempel AB
#UPPGIFT 7011 20250101
#UPPGIFT 7012 20251231
#UPPGIFT 7281 36300
#UPPGIFT 7301 25000
#UPPGIFT 7302 6987
#UPPGIFT 7369 2500
#UPPGIFT 7368 1813
#UPPGIFT 7410 10000
#UPPGIFT 7513 1200
#UPPGIFT 7528 1813
#UPPGIFT 7450 6987
#BLANKETTSLUT
#BLANKETT INK2S-2025P4
#IDENTITET 165560000100 20260301 101500
#NAMN Exempel AB
#UPPGIFT 7011 20250101
#UPPGIFT 7012 20251231
#UPPGIFT 7650 6987
#UPPGIFT 7651 1813
#UPPGIFT 7670 8800
#UPPGIFT 8041 X
#UPPGIFT 8045 X
#BLANKETTSLUT
#FIL_SLUT
";

const INFO: &str = "\
#DATABESKRIVNING_START
#PRODUKT SRU
#SKAPAD 20260301 101500
#PROGRAM accounting 0.0.0-test
#FILNAMN BLANKETTER.SRU
#DATABESKRIVNING_SLUT
#MEDIELEV_START
#ORGNR 165560000100
#NAMN Exempel AB
#POSTNR 12345
#POSTORT SKATTSTAD
#MEDIELEV_SLUT
";

#[test]
fn test_write_blanketter_worked_example_matches_golden_bytes() {
    let bytes = write_blanketter(&worked_blocks("Exempel AB")).unwrap();
    assert_eq!(bytes, crlf(BLANKETTER));
}

#[test]
fn test_write_info_worked_example_matches_golden_bytes() {
    let bytes = write_info(&info("Exempel AB", "12345")).unwrap();
    assert_eq!(bytes, crlf(INFO));
}

#[test]
fn test_write_blanketter_ink2_block_has_no_namn_record() {
    let text = String::from_utf8(write_blanketter(&worked_blocks("Exempel AB")).unwrap()).unwrap();
    let blocks: Vec<&str> = text.split("#BLANKETTSLUT").collect();
    assert!(!blocks[0].contains("#NAMN"));
    assert!(blocks[1].contains("#NAMN") && blocks[2].contains("#NAMN"));
}

#[test]
fn test_write_info_encodes_aring_as_latin1_byte() {
    let bytes = write_info(&info("Åkesson AB", "12345")).unwrap();
    let needle = [b"#NAMN ".as_slice(), &[0xC5], b"kesson AB"].concat();
    assert!(bytes.windows(needle.len()).any(|w| w == needle));
}

#[test]
fn test_write_blanketter_encodes_namn_as_latin1_byte() {
    let bytes = write_blanketter(&worked_blocks("Åkesson AB")).unwrap();
    let needle = [b"#NAMN ".as_slice(), &[0xC5], b"kesson AB"].concat();
    assert!(bytes.windows(needle.len()).any(|w| w == needle));
    assert!(!bytes.windows(2).any(|w| w == [0xC3, 0x85]));
}

#[test]
fn test_write_info_rejects_unencodable_char() {
    let err = write_info(&info("Euro € AB", "12345")).unwrap_err();
    assert_eq!(err, SruError::Unencodable('€'));
}

#[test]
fn test_write_info_rejects_hash_in_name() {
    let err = write_info(&info("A#B AB", "12345")).unwrap_err();
    assert_eq!(err, SruError::HashInString("A#B AB".into()));
}

#[test]
fn test_write_info_rejects_bad_postnummer() {
    let err = write_info(&info("Exempel AB", "123 45")).unwrap_err();
    assert_eq!(err, SruError::InvalidPostnummer("123 45".into()));
}

#[test]
fn test_write_info_writes_optional_records_in_order() {
    let mut data = info("Exempel AB", "12345");
    data.sender.adress = Some("Gatan 1".into());
    data.sender.telefon = Some("0701234567".into());
    let text = String::from_utf8(write_info(&data).unwrap()).unwrap();
    let adress = text.find("#ADRESS Gatan 1").unwrap();
    let postnr = text.find("#POSTNR").unwrap();
    let telefon = text.find("#TELEFON 0701234567").unwrap();
    assert!(adress < postnr && postnr < telefon);
}
