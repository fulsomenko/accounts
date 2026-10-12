use super::fixture::{d, ink2s_of, kr, map, n, worked_ink2, worked_ink2r, worked_ink2s, year_2025};
use crate::sru::{ink2s_values, FieldTable, FieldValue, Ink2sAdjustments, Ink2sAnswers, SruError};

fn adjust(code: u16, value: i64) -> Ink2sAdjustments {
    Ink2sAdjustments([(code, value)].into_iter().collect())
}

#[test]
fn test_ink2s_worked_example_fields() {
    let values = worked_ink2s();
    let codes: Vec<u16> = values.0.iter().map(|(c, _)| *c).collect();
    assert_eq!(codes, vec![7011, 7012, 7650, 7651, 7670, 8041, 8045]);
    assert_eq!(values.amount(7670), 8_800);
    assert_eq!(values.get(8041), Some(&FieldValue::Flag));
}

#[test]
fn test_ink2s_answers_select_ja_flags() {
    let answers = Ink2sAnswers {
        uppdragstagare_bitratt: true,
        reviderad: true,
    };
    let table = FieldTable::ink2s().unwrap();
    let values = ink2s_values(
        &table,
        &worked_ink2r(),
        answers,
        &Ink2sAdjustments::default(),
        &year_2025(),
    )
    .unwrap();
    assert!(values.get(8040).is_some() && values.get(8044).is_some());
    assert!(values.get(8041).is_none() && values.get(8045).is_none());
}

#[test]
fn test_ink2s_adjustment_feeds_overskott() {
    let values = ink2s_of(&worked_ink2r(), &adjust(7653, 200)).unwrap();
    assert_eq!(values.amount(7653), 200);
    assert_eq!(values.amount(7670), 9_000);
}

#[test]
fn test_ink2s_minus_adjustment_reduces_overskott() {
    let values = ink2s_of(&worked_ink2r(), &adjust(7751, 800)).unwrap();
    assert_eq!(values.amount(7670), 8_000);
}

#[test]
fn test_ink2s_rejects_adjustment_on_rule_field() {
    let err = ink2s_of(&worked_ink2r(), &adjust(7670, 1)).unwrap_err();
    assert_eq!(err, SruError::NotAnInputField { code: 7670 });
}

#[test]
fn test_ink2s_rejects_adjustment_on_unknown_field() {
    let err = ink2s_of(&worked_ink2r(), &adjust(1234, 1)).unwrap_err();
    assert_eq!(err, SruError::NotAnInputField { code: 1234 });
}

#[test]
fn test_ink2s_rejects_7672_adjustment() {
    let err = ink2s_of(&worked_ink2r(), &adjust(7672, 1)).unwrap_err();
    assert_eq!(err, SruError::UnsupportedInput { code: 7672 });
}

#[test]
fn test_ink2s_underskott_when_negative() {
    let result = map(&[(3001, kr(-1_000)), (6570, kr(1_500))]);
    let ink2r = super::fixture::ink2r_of(&map(&[]), &result).unwrap();
    let values = ink2s_of(&ink2r, &Ink2sAdjustments::default()).unwrap();
    assert_eq!(values.amount(7750), 500);
    assert_eq!(values.amount(7770), 500);
    assert!(values.get(7670).is_none());
}

#[test]
fn test_ink2s_numeric_b_adjustment_rejects_negative() {
    let err = ink2s_of(&worked_ink2r(), &adjust(7654, -1)).unwrap_err();
    assert_eq!(
        err,
        SruError::NegativeNotAllowed {
            code: 7654,
            value: -1
        }
    );
}

#[test]
fn test_ink2_page1_carries_overskott_as_7104() {
    let values = worked_ink2();
    assert_eq!(values.0[0], (7011, FieldValue::Date(d(2025, 1, 1))));
    assert_eq!(values.0[1], (7012, FieldValue::Date(d(2025, 12, 31))));
    assert_eq!(values.amount(7104), 8_800);
    assert!(values.get(7114).is_none());
    let _ = n(1930);
}
