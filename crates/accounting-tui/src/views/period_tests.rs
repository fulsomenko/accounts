use super::period::*;
use crate::views::test_fixtures::{d, year_2025, year_2026, years};
use accounting_domain::settings::VatPeriod;
use chrono::NaiveDate;

fn selector(today: NaiveDate, vat: Option<VatPeriod>) -> PeriodSelector {
    PeriodSelector::new(years(), vat, today).unwrap()
}

#[test]
fn test_selector_starts_on_year_containing_today() {
    let s = selector(d(2025, 6, 1), None);
    assert_eq!(s.current(), &Period::FiscalYear(year_2025().id()));
}

#[test]
fn test_selector_falls_back_to_latest_year_when_today_outside() {
    let s = selector(d(2031, 6, 1), None);
    assert_eq!(s.current(), &Period::FiscalYear(year_2026().id()));
}

#[test]
fn test_selector_without_years_is_none() {
    assert!(PeriodSelector::new(Vec::new(), None, d(2026, 1, 1)).is_none());
}

#[test]
fn test_previous_stops_at_first_year() {
    let mut s = selector(d(2026, 6, 1), None);
    assert!(s.previous());
    assert_eq!(s.current(), &Period::FiscalYear(year_2025().id()));
    assert!(!s.previous());
    assert!(s.next());
    assert!(!s.next());
}

#[test]
fn test_moms_step_quarterly_2026_05_10_is_q2_via_d7() {
    let mut s = selector(d(2026, 5, 10), Some(VatPeriod::Quarterly));
    assert!(s.use_vat_period());
    let q2 = Period::Moms {
        start: d(2026, 4, 1),
        end: d(2026, 6, 30),
    };
    assert_eq!(s.current(), &q2);
    assert!(!s.next());
    assert!(s.previous());
    assert_eq!(
        s.current(),
        &Period::Moms {
            start: d(2026, 1, 1),
            end: d(2026, 3, 31)
        }
    );
}

#[test]
fn test_moms_previous_crosses_into_prior_year() {
    let mut s = selector(d(2026, 1, 20), Some(VatPeriod::Quarterly));
    assert!(s.use_vat_period());
    assert!(s.previous());
    assert_eq!(
        s.current(),
        &Period::Moms {
            start: d(2025, 10, 1),
            end: d(2025, 12, 31)
        }
    );
}

#[test]
fn test_moms_disabled_when_vat_period_none() {
    let mut s = selector(d(2026, 5, 10), None);
    assert!(!s.use_vat_period());
    assert_eq!(s.current(), &Period::FiscalYear(year_2026().id()));
}

#[test]
fn test_anchor_is_today_inside_selected_year() {
    assert_eq!(anchor(&year_2026(), d(2026, 5, 10)), d(2026, 5, 10));
}

#[test]
fn test_anchor_is_year_end_when_today_outside_selected_year() {
    assert_eq!(anchor(&year_2025(), d(2026, 5, 10)), d(2025, 12, 31));
}

#[test]
fn test_as_of_steps_between_year_anchors() {
    let mut s = selector(d(2026, 5, 10), None);
    s.use_as_of();
    assert_eq!(s.current(), &Period::AsOf(d(2026, 5, 10)));
    assert!(s.previous());
    assert_eq!(s.current(), &Period::AsOf(d(2025, 12, 31)));
}

#[test]
fn test_parse_input_range_and_single_date() {
    assert_eq!(
        PeriodSelector::parse_input("2026-01-01"),
        Ok(Period::AsOf(d(2026, 1, 1)))
    );
    assert_eq!(
        PeriodSelector::parse_input(" 2026-01-01..2026-03-31 "),
        Ok(Period::Range {
            from: d(2026, 1, 1),
            to: d(2026, 3, 31)
        })
    );
    assert_eq!(
        PeriodSelector::parse_input("nope"),
        Err(PeriodError::Unparseable("nope".to_string()))
    );
}

#[test]
fn test_set_range_rejects_inverted() {
    let mut s = selector(d(2026, 5, 10), None);
    let err = s.set_range(d(2026, 3, 1), d(2026, 2, 1));
    assert_eq!(
        err,
        Err(PeriodError::Inverted {
            from: d(2026, 3, 1),
            to: d(2026, 2, 1)
        })
    );
}
