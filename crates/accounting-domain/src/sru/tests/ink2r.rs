use super::fixture::{ink2r_of, kr, map, n, worked_balances, worked_ink2r, worked_result};
use crate::money::Amount;
use crate::sru::{ink2r_values, FieldTable, FieldValue, FieldValues, RangeTable, SruError};

fn amounts(values: &FieldValues) -> Vec<(u16, i64)> {
    values
        .0
        .iter()
        .filter_map(|(c, v)| match v {
            FieldValue::Amount(a) => Some((*c, *a)),
            _ => None,
        })
        .collect()
}

fn single(balances: &[(u16, Amount)], result: &[(u16, Amount)]) -> Vec<(u16, i64)> {
    amounts(&ink2r_of(&map(balances), &map(result)).unwrap())
}

#[test]
fn test_ink2r_values_worked_example() {
    let values = worked_ink2r();
    assert_eq!(values.0[0].0, 7011);
    assert_eq!(values.0[1].0, 7012);
    assert_eq!(
        amounts(&values),
        vec![
            (7281, 36_300),
            (7301, 25_000),
            (7302, 6_987),
            (7369, 2_500),
            (7368, 1_813),
            (7410, 10_000),
            (7513, 1_200),
            (7528, 1_813),
            (7450, 6_987),
        ]
    );
}

#[test]
fn test_ink2r_balance_sheet_sides_equal_before_rounding() {
    let values = amounts(&worked_ink2r());
    let side = |range: std::ops::RangeInclusive<u16>| -> i64 {
        values
            .iter()
            .filter(|(c, _)| range.contains(c))
            .map(|(_, v)| v)
            .sum()
    };
    assert_eq!(side(7201..=7299), side(7300..=7399));
}

#[test]
fn test_ink2r_contra_asset_reduces_field() {
    let got = single(&[(1220, kr(10_000)), (1229, kr(-2_000))], &[]);
    assert_eq!(got, vec![(7215, 8_000)]);
}

#[test]
fn test_ink2r_net_pair_positive_goes_to_plus_code() {
    let got = single(&[], &[(8010, kr(-500))]);
    assert_eq!(got, vec![(7414, 500), (7450, 500)]);
}

#[test]
fn test_ink2r_net_pair_negative_goes_to_minus_code() {
    let got = single(&[], &[(8010, kr(300))]);
    assert_eq!(got, vec![(7518, 300), (7550, 300)]);
}

#[test]
fn test_ink2r_loss_year_writes_7550_not_7450() {
    let got = single(&[], &[(3001, kr(-1_000)), (6570, kr(1_500))]);
    assert!(got.contains(&(7550, 500)));
    assert!(!got.iter().any(|(c, _)| *c == 7450));
}

#[test]
fn test_ink2r_skips_8999_closing_account() {
    let with = single(&[], &[(3001, kr(-1_000)), (8999, kr(1_000))]);
    let without = single(&[], &[(3001, kr(-1_000))]);
    assert_eq!(with, without);
}

#[test]
fn test_ink2r_account_outside_the_ranges_with_balance_errors() {
    let err = ink2r_of(&map(&[(2013, kr(100))]), &map(&[])).unwrap_err();
    assert_eq!(err, SruError::MissingSruCode { account: n(2013) });
}

#[test]
fn test_ink2r_unknown_sru_code_errors() {
    let table = FieldTable::ink2r().unwrap();
    let ranges = RangeTable::parse("sru;first;last;excluded\n9999;1930;1930;\n").unwrap();
    let year = super::fixture::year_2025();
    let balances = map(&[(1930, kr(100))]);
    let err = ink2r_values(&table, &ranges, &balances, &map(&[]), &year).unwrap_err();
    assert_eq!(
        err,
        SruError::UnknownSruCode {
            account: n(1930),
            code: 9999,
            blankett: "INK2R"
        }
    );
}

#[test]
fn test_ink2r_rounds_each_field_half_away_from_zero() {
    let up = single(&[], &[(6570, Amount::from_ore(120_050))]);
    let down = single(&[], &[(6570, Amount::from_ore(120_049))]);
    assert!(up.contains(&(7513, 1_201)));
    assert!(down.contains(&(7513, 1_200)));
}

#[test]
fn test_ink2r_numeric_b_field_rejects_negative() {
    let err = ink2r_of(&map(&[]), &map(&[(8810, kr(-5))])).unwrap_err();
    assert_eq!(
        err,
        SruError::NegativeNotAllowed {
            code: 7525,
            value: -5
        }
    );
}

#[test]
fn test_ink2r_liability_debit_balance_is_negative() {
    let got = single(&[(2440, kr(300))], &[]);
    assert_eq!(got, vec![(7365, -300)]);
}

#[test]
fn test_ink2r_balances_and_result_are_independent_inputs() {
    let values = ink2r_of(&worked_balances(), &worked_result()).unwrap();
    assert_eq!(values, worked_ink2r());
}
