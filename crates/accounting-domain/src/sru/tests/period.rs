use super::fixture::d;
use crate::sru::BlankettPeriod;

fn label(y: i32, m: u32, day: u32) -> String {
    BlankettPeriod::from_year_end(d(y, m, day)).to_string()
}

#[test]
fn test_blankett_period_end_april_is_p1() {
    assert_eq!(label(2025, 4, 30), "2025P1");
}

#[test]
fn test_blankett_period_end_june_is_p2() {
    assert_eq!(label(2025, 6, 30), "2025P2");
}

#[test]
fn test_blankett_period_end_august_is_p3() {
    assert_eq!(label(2025, 8, 31), "2025P3");
}

#[test]
fn test_blankett_period_end_december_is_p4() {
    assert_eq!(label(2025, 12, 31), "2025P4");
}

#[test]
fn test_blankett_period_uses_end_year_for_broken_year() {
    assert_eq!(label(2025, 6, 30), "2025P2");
    assert_eq!(BlankettPeriod::from_year_end(d(2025, 6, 30)).year, 2025);
}
