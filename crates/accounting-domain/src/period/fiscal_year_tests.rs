use super::*;
use crate::id_gen::SequentialIdGen;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn id() -> FiscalYearId {
    FiscalYearId::generate(&SequentialIdGen::new())
}

fn year(start: NaiveDate, end: NaiveDate) -> FiscalYear {
    FiscalYear::create(id(), start, end, &[]).unwrap()
}

#[test]
fn test_create_second_year_requires_contiguous_twelve_months() {
    let first = year(d(2025, 3, 17), d(2025, 12, 31));
    let existing = [first];
    assert!(FiscalYear::create(id(), d(2026, 1, 1), d(2026, 12, 31), &existing).is_ok());
    assert_eq!(
        FiscalYear::create(id(), d(2026, 2, 1), d(2027, 1, 31), &existing),
        Err(FiscalYearError::NotContiguous {
            expected: d(2026, 1, 1)
        })
    );
    assert_eq!(
        FiscalYear::create(id(), d(2026, 1, 1), d(2027, 3, 31), &existing),
        Err(FiscalYearError::NotTwelveMonths {
            start: d(2026, 1, 1),
            end: d(2027, 3, 31)
        })
    );
}

#[test]
fn test_create_first_year_allows_any_start_day_up_to_18_months() {
    assert!(FiscalYear::create(id(), d(2025, 3, 17), d(2026, 8, 31), &[]).is_ok());
    assert!(FiscalYear::create(id(), d(2025, 1, 1), d(2026, 6, 30), &[]).is_ok());
    assert_eq!(
        FiscalYear::create(id(), d(2025, 3, 17), d(2026, 9, 30), &[]),
        Err(FiscalYearError::FirstYearTooLong { months: 19 })
    );
}

#[test]
fn test_create_first_year_may_be_short() {
    assert!(FiscalYear::create(id(), d(2025, 11, 4), d(2025, 12, 31), &[]).is_ok());
}

#[test]
fn test_create_rejects_end_not_month_end() {
    assert_eq!(
        FiscalYear::create(id(), d(2025, 1, 1), d(2025, 12, 30), &[]),
        Err(FiscalYearError::EndNotMonthEnd {
            end: d(2025, 12, 30)
        })
    );
    assert!(FiscalYear::create(id(), d(2024, 1, 1), d(2024, 2, 28), &[]).is_err());
    assert!(FiscalYear::create(id(), d(2024, 1, 1), d(2024, 2, 29), &[]).is_ok());
}

#[test]
fn test_create_rejects_end_before_start() {
    assert_eq!(
        FiscalYear::create(id(), d(2025, 6, 1), d(2025, 3, 31), &[]),
        Err(FiscalYearError::EndBeforeStart {
            start: d(2025, 6, 1),
            end: d(2025, 3, 31)
        })
    );
}

#[test]
fn test_create_brutet_year_contiguous() {
    let existing = [year(d(2025, 5, 1), d(2026, 4, 30))];
    assert!(FiscalYear::create(id(), d(2026, 5, 1), d(2027, 4, 30), &existing).is_ok());
}

#[test]
fn test_create_rejects_prepending_before_first_year() {
    let existing = [year(d(2026, 1, 1), d(2026, 12, 31))];
    assert_eq!(
        FiscalYear::create(id(), d(2025, 1, 1), d(2025, 12, 31), &existing),
        Err(FiscalYearError::NotContiguous {
            expected: d(2027, 1, 1)
        })
    );
}

#[test]
fn test_create_uses_latest_year_regardless_of_slice_order() {
    let a = year(d(2025, 1, 1), d(2025, 12, 31));
    let b = FiscalYear::create(
        id(),
        d(2026, 1, 1),
        d(2026, 12, 31),
        std::slice::from_ref(&a),
    )
    .unwrap();
    let existing = [b, a];
    assert!(FiscalYear::create(id(), d(2027, 1, 1), d(2027, 12, 31), &existing).is_ok());
    assert_eq!(
        FiscalYear::create(id(), d(2026, 1, 1), d(2026, 12, 31), &existing),
        Err(FiscalYearError::NotContiguous {
            expected: d(2027, 1, 1)
        })
    );
}

#[test]
fn test_new_year_is_open_and_contains_bounds() {
    let y = year(d(2025, 1, 1), d(2025, 12, 31));
    assert!(y.is_open());
    assert_eq!(y.status(), FiscalYearStatus::Open);
    assert!(y.contains(d(2025, 1, 1)));
    assert!(y.contains(d(2025, 12, 31)));
    assert!(!y.contains(d(2024, 12, 31)));
    assert!(!y.contains(d(2026, 1, 1)));
}

#[test]
fn test_mark_closed_once_then_already_closed() {
    let mut y = year(d(2025, 1, 1), d(2025, 12, 31));
    assert_eq!(y.mark_closed(), Ok(()));
    assert!(!y.is_open());
    assert_eq!(
        y.mark_closed(),
        Err(FiscalYearError::AlreadyClosed {
            start: d(2025, 1, 1),
            end: d(2025, 12, 31)
        })
    );
}

#[test]
fn test_year_containing_finds_correct_year_or_none() {
    let a = year(d(2025, 1, 1), d(2025, 12, 31));
    let b = FiscalYear::create(
        id(),
        d(2026, 1, 1),
        d(2026, 12, 31),
        std::slice::from_ref(&a),
    )
    .unwrap();
    let years = [a.clone(), b.clone()];
    assert_eq!(year_containing(d(2025, 6, 1), &years), Some(&a));
    assert_eq!(year_containing(d(2026, 1, 1), &years), Some(&b));
    assert_eq!(year_containing(d(2027, 1, 1), &years), None);
}

#[test]
fn test_fiscal_year_error_maps_to_accounting_error() {
    let closed = FiscalYearError::AlreadyClosed {
        start: d(2025, 1, 1),
        end: d(2025, 12, 31),
    };
    assert!(matches!(
        AccountingError::from(closed),
        AccountingError::FiscalYearAlreadyClosed { year: 2025 }
    ));
    let other = FiscalYearError::EndNotMonthEnd {
        end: d(2025, 12, 30),
    };
    assert!(matches!(
        AccountingError::from(other),
        AccountingError::InvalidInput { .. }
    ));
}
