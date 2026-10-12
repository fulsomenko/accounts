use super::fixture::n;
use crate::chart::bas2026;
use crate::sru::{account_to_sru, FieldTable, RangeKind, RangeTable, SruError};

#[test]
fn test_ink2_range_table_covers_every_balance_and_result_account_in_bas2026() {
    let ranges = RangeTable::ink2().unwrap();
    let fields = FieldTable::ink2r().unwrap();
    for account in bas2026().unwrap() {
        match ranges.kind_of(account.number) {
            Some(RangeKind::Field(code)) => {
                assert!(fields.get(code.get()).is_some(), "{}", account.number)
            }
            Some(_) => {}
            None => panic!("account {} has no INK2 range", account.number),
        }
    }
}

#[test]
fn test_ink2_range_table_excludes_listed_accounts() {
    let ranges = RangeTable::ink2().unwrap();
    assert_eq!(ranges.kind_of(n(8999)), Some(RangeKind::Closing));
    assert_eq!(ranges.kind_of(n(2013)), Some(RangeKind::NotAb));
    assert_eq!(account_to_sru(n(8999)), None);
}

#[test]
fn test_ink2_range_table_maps_workbook_examples() {
    let code = |v: u16| account_to_sru(n(v)).map(|c| c.get());
    assert_eq!(code(1088), Some(7202));
    assert_eq!(code(1089), Some(7201));
    assert_eq!(code(1930), Some(7281));
    assert_eq!(code(2373), Some(7354));
    assert_eq!(code(2492), Some(7366));
    assert_eq!(code(6570), Some(7513));
}

#[test]
fn test_ink2_range_table_rejects_overlap() {
    let csv = "sru;first;last;excluded\n7201;1000;1099;\n7202;1050;1060;\n";
    assert!(matches!(
        RangeTable::parse(csv),
        Err(SruError::Table { line: 3, .. })
    ));
}
