use super::golden_tests::FIXTURE;
use super::model::{BalanceKind, Sie4Document};
use super::parse_sie4;
use super::test_docs::{doc, doc_with};
use crate::money::Amount;
use chrono::NaiveDate;

fn parse(records: &[&str]) -> Sie4Document {
    parse_sie4(&doc(records)).expect("parses")
}

fn kr(s: &str) -> Amount {
    s.parse().expect("amount")
}

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("date")
}

#[test]
fn test_parse_sie4_reads_all_header_records() {
    let parsed = parse(&[
        "#ORGNR 556677-8899",
        "#KPTYP EUBAS97",
        "#RAR -1 20250101 20251231",
    ]);
    assert_eq!(parsed.program_name, "t");
    assert_eq!(parsed.program_version, "1");
    assert_eq!(parsed.generated_on, d(2026, 1, 1));
    assert_eq!(parsed.company_name, "T");
    assert_eq!(parsed.org_number.as_deref(), Some("556677-8899"));
    assert_eq!(parsed.chart_type.as_deref(), Some("EUBAS97"));
    let years: Vec<(i32, NaiveDate)> = parsed.years.iter().map(|y| (y.index, y.start)).collect();
    assert_eq!(years, vec![(0, d(2026, 1, 1)), (-1, d(2025, 1, 1))]);
}

#[test]
fn test_parse_sie4_ignores_unknown_labels_and_trailing_fields() {
    let parsed = parse(&["#FOO 1 2", "#KTYP 1510 T", "#UB 0 1930 10.00 5 extra"]);
    assert_eq!(parsed.balances.len(), 1);
    assert_eq!(parsed.balances[0].kind, BalanceKind::Ub);
    assert_eq!(parsed.balances[0].amount, kr("10.00"));
}

#[test]
fn test_parse_sie4_accepts_crlf_and_blank_lines() {
    let spaced: Vec<u8> = FIXTURE
        .iter()
        .flat_map(|b| match b {
            b'\n' => b"\r\n\r\n".to_vec(),
            other => vec![*other],
        })
        .collect();
    assert_eq!(parse_sie4(&spaced), parse_sie4(FIXTURE));
}

#[test]
fn test_parse_sie4_ver_with_empty_series_and_number() {
    let parsed = parse(&["#VER \"\" \"\" 20260105 \"x\"", "{", "}"]);
    assert_eq!(parsed.vouchers[0].series, "");
    assert_eq!(parsed.vouchers[0].number, None);
    assert_eq!(parsed.vouchers[0].date, d(2026, 1, 5));
}

#[test]
fn test_parse_sie4_rejects_three_decimals() {
    let err = parse_sie4(&doc(&["#UB 0 1930 1.005"])).unwrap_err();
    assert_eq!(err.line, 8);
    assert!(err.message.contains("1.005"), "{}", err.message);
}

#[test]
fn test_parse_sie4_rejects_plus_sign_and_comma() {
    for bad in ["+10.00", "10,00"] {
        let err = parse_sie4(&doc(&[&format!("#UB 0 1930 {bad}")])).unwrap_err();
        assert_eq!(err.line, 8, "{bad}");
    }
}

#[test]
fn test_parse_sie4_rejects_non_pc8_format() {
    let err = parse_sie4(&doc_with("UTF8", "4", &[])).unwrap_err();
    assert_eq!(err.line, 3);
    assert!(err.message.contains("PC8"), "{}", err.message);
}

#[test]
fn test_parse_sie4_rejects_sietyp_other_than_4() {
    let err = parse_sie4(&doc_with("PC8", "2", &[])).unwrap_err();
    assert_eq!(err.line, 5);
    assert!(err.message.contains("#SIETYP"), "{}", err.message);
}

#[test]
fn test_parse_sie4_rejects_trans_outside_block() {
    let err = parse_sie4(&doc(&["#TRANS 1930 {} 1.00"])).unwrap_err();
    assert_eq!(err.line, 8);
    assert!(err.message.contains("#TRANS"), "{}", err.message);
}

#[test]
fn test_parse_sie4_trans_without_object_list_is_error() {
    let records = ["#VER A 1 20260105 \"x\"", "{", "#TRANS 1930 25000.00", "}"];
    let err = parse_sie4(&doc(&records)).unwrap_err();
    assert_eq!(err.line, 10);
    assert!(err.message.contains("object list"), "{}", err.message);
}

#[test]
fn test_parse_sie4_rejects_unclosed_block_and_missing_block() {
    let unclosed = parse_sie4(&doc(&["#VER A 1 20260105 \"x\"", "{"]));
    assert!(unclosed.is_err());
    let missing = parse_sie4(&doc(&["#VER A 1 20260105 \"x\"", "#UB 0 1930 1.00"]));
    assert_eq!(missing.unwrap_err().line, 9);
}

#[test]
fn test_parse_sie4_sru_before_konto_attaches_to_account() {
    let parsed = parse(&["#SRU 1930 7281", "#KONTO 1930 \"Bank\""]);
    assert_eq!(parsed.accounts.len(), 1);
    assert_eq!(parsed.accounts[0].number, 1930);
    assert_eq!(parsed.accounts[0].name, "Bank");
    assert_eq!(parsed.accounts[0].sru_codes, vec!["7281".to_string()]);
}

#[test]
fn test_parse_sie4_ksumma_without_closing_is_truncated() {
    let err = parse_sie4(&doc(&["#KSUMMA"])).unwrap_err();
    assert!(err.message.contains("#KSUMMA"), "{}", err.message);
    assert!(parse_sie4(&doc(&["#KSUMMA", "#KSUMMA 123"])).is_ok());
}

#[test]
fn test_parse_sie4_rtrans_btrans_ignored_trans_kept() {
    let records = [
        "#VER A 1 20260105 \"x\"",
        "{",
        "#TRANS 1910 {} -1000.00",
        "#TRANS 2640 {} 200.00",
        "#RTRANS 2640 {} 200.00",
        "#BTRANS 6250 {} 800.00 20260105 \"fel\"",
        "#TRANS 6250 {} 800.00",
        "}",
    ];
    let parsed = parse(&records);
    let lines: Vec<(u32, Amount)> = parsed.vouchers[0]
        .transactions
        .iter()
        .map(|t| (t.account, t.amount))
        .collect();
    let expected = vec![
        (1910, kr("-1000.00")),
        (2640, kr("200.00")),
        (6250, kr("800.00")),
    ];
    assert_eq!(lines, expected);
}

#[test]
fn test_parse_sie4_trans_reads_date_text_and_object_flag() {
    let records = [
        "#VER A 1 20260105 \"x\" 20260106 \"max\"",
        "{",
        "#TRANS 1930 {\"1\" \"7\"} 5.00 20260105 \"rad\"",
        "}",
    ];
    let v = &parse(&records).vouchers[0];
    assert_eq!(v.registered_on, Some(d(2026, 1, 6)));
    assert_eq!(v.sign.as_deref(), Some("max"));
    let t = &v.transactions[0];
    assert_eq!(t.date, Some(d(2026, 1, 5)));
    assert_eq!(t.text.as_deref(), Some("rad"));
    assert!(t.has_objects);
}

#[test]
fn test_parse_sie4_requires_gen_and_fnamn() {
    let no_gen = "#SIETYP 4\n#FNAMN \"T\"\n".as_bytes();
    assert!(parse_sie4(no_gen).is_err());
    let no_fnamn = "#GEN 20260101\n#SIETYP 4\n".as_bytes();
    assert!(parse_sie4(no_fnamn).is_err());
}
