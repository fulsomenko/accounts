use super::*;
use crate::codes::SeriesCode;
use crate::id_gen::SequentialIdGen;
use crate::ids::FiscalYearId;
use crate::org_number::OrgNumber;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn settings() -> CompanySettings {
    CompanySettings::new(
        "Acme AB",
        OrgNumber::parse("556036-0793").unwrap(),
        None,
        SeriesCode::default(),
    )
    .unwrap()
}

fn two_years() -> Vec<FiscalYear> {
    let ids = SequentialIdGen::new();
    let a = FiscalYear::create(
        FiscalYearId::generate(&ids),
        d(2025, 1, 1),
        d(2025, 12, 31),
        &[],
    )
    .unwrap();
    let b = FiscalYear::create(
        FiscalYearId::generate(&ids),
        d(2026, 1, 1),
        d(2026, 12, 31),
        std::slice::from_ref(&a),
    )
    .unwrap();
    vec![a, b]
}

#[test]
fn test_postable_year_returns_open_year_containing_date() {
    let years = two_years();
    let got = postable_year(d(2026, 5, 5), &years, &settings()).unwrap();
    assert_eq!(got.id(), years[1].id());
}

#[test]
fn test_postable_rejects_date_outside_all_years() {
    let years = two_years();
    assert_eq!(
        postable_year(d(2027, 1, 1), &years, &settings()),
        Err(NotPostable::NoFiscalYear {
            date: d(2027, 1, 1)
        })
    );
}

#[test]
fn test_postable_rejects_closed_year_before_lock_check() {
    let mut years = two_years();
    years[0].mark_closed().unwrap();
    let mut s = settings();
    s.lock_through(d(2025, 12, 31)).unwrap();
    assert_eq!(
        postable_year(d(2025, 6, 1), &years, &s),
        Err(NotPostable::YearClosed {
            date: d(2025, 6, 1),
            start: d(2025, 1, 1),
            end: d(2025, 12, 31)
        })
    );
}

#[test]
fn test_postable_rejects_on_lock_date_accepts_day_after() {
    let years = two_years();
    let mut s = settings();
    s.lock_through(d(2026, 3, 31)).unwrap();
    assert_eq!(
        postable_year(d(2026, 3, 31), &years, &s),
        Err(NotPostable::PeriodLocked {
            date: d(2026, 3, 31),
            locked_through: d(2026, 3, 31)
        })
    );
    assert!(postable_year(d(2026, 4, 1), &years, &s).is_ok());
}

#[test]
fn test_date_is_postable_agrees_with_postable_year() {
    let years = two_years();
    let mut s = settings();
    s.lock_through(d(2026, 3, 31)).unwrap();
    for date in [d(2024, 1, 1), d(2026, 3, 31), d(2026, 4, 1), d(2027, 1, 1)] {
        assert_eq!(
            date_is_postable(date, &years, &s),
            postable_year(date, &years, &s).is_ok()
        );
    }
}

#[test]
fn test_not_postable_maps_to_accounting_error() {
    let date = d(2026, 1, 1);
    assert!(matches!(
        AccountingError::from(NotPostable::NoFiscalYear { date }),
        AccountingError::InvalidInput { .. }
    ));
    assert!(matches!(
        AccountingError::from(NotPostable::YearClosed {
            date,
            start: date,
            end: date
        }),
        AccountingError::PeriodLocked { .. }
    ));
    assert!(matches!(
        AccountingError::from(NotPostable::PeriodLocked {
            date,
            locked_through: date
        }),
        AccountingError::PeriodLocked { .. }
    ));
}
