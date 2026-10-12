use crate::sru::{FieldRule, FieldSign, FieldTable, SruDatatype, SruError};

#[test]
fn test_ink2r_table_edition_is_2026p4() {
    let table = FieldTable::ink2r().unwrap();
    assert_eq!(table.edition, "2026P4;INK2R_SKV2002-34-01-26-04");
}

#[test]
fn test_ink2r_table_parses_all_rows() {
    let table = FieldTable::ink2r().unwrap();
    assert_eq!(table.fields.len(), 86);
    let mut codes: Vec<u16> = table.fields.iter().map(|f| f.code).collect();
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(codes.len(), 86);
    let assets = table.get(7281).unwrap();
    assert_eq!(assets.sign, FieldSign::Star);
    assert_eq!(assets.datatype, SruDatatype::NumeriskA);
    assert_eq!(assets.rule, FieldRule::Sru);
    assert_eq!(
        table.get(7414).unwrap().rule,
        FieldRule::Net {
            plus: 7414,
            minus: 7518
        }
    );
}

#[test]
fn test_ink2s_table_parses_all_rows() {
    let table = FieldTable::ink2s().unwrap();
    assert_eq!(table.fields.len(), 50);
    assert_eq!(
        table.get(7670).unwrap().rule,
        FieldRule::Rule("overskott".into())
    );
    assert_eq!(
        table.get(8041).unwrap().rule,
        FieldRule::Flag("uppdragstagare_nej".into())
    );
}

const HEADER: &str = "# edition;X\nfield_code;label;sign;datatype;sru_codes_or_rule\n";

#[test]
fn test_field_table_rejects_unknown_rule() {
    let csv = format!("{HEADER}7201;Label;*;Numeriskt_A;foo\n");
    let err = FieldTable::parse(&csv).unwrap_err();
    assert!(matches!(err, SruError::Table { line: 3, .. }), "{err:?}");
}

#[test]
fn test_field_table_rejects_duplicate_code() {
    let row = "7201;Label;*;Numeriskt_A;sru\n";
    let err = FieldTable::parse(&format!("{HEADER}{row}{row}")).unwrap_err();
    assert!(matches!(err, SruError::Table { line: 4, .. }), "{err:?}");
}

#[test]
fn test_field_table_requires_edition_line() {
    let csv = "field_code;label;sign;datatype;sru_codes_or_rule\n";
    assert!(matches!(
        FieldTable::parse(csv),
        Err(SruError::Table { .. })
    ));
}
