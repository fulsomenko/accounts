use crate::ids::FiscalYearId;
use crate::moms::{moms_period_containing, moms_periods_in_year, MomsError};
use crate::period::{FiscalYear, FiscalYearStatus};
use crate::reports::DateRange;
use crate::test_fixtures::{d, fy2025};
use crate::VatPeriod;
use uuid::Uuid;

fn range(from: chrono::NaiveDate, to: chrono::NaiveDate) -> DateRange {
    DateRange::new(from, to).unwrap()
}

fn year(from: chrono::NaiveDate, to: chrono::NaiveDate) -> FiscalYear {
    FiscalYear::restore(
        FiscalYearId::from(Uuid::from_u128(9)),
        from,
        to,
        FiscalYearStatus::Open,
    )
}

#[test]
fn test_monthly_period_is_calendar_month() {
    let got = moms_period_containing(d(2025, 2, 14), VatPeriod::Monthly, &fy2025()).unwrap();
    assert_eq!(got, range(d(2025, 2, 1), d(2025, 2, 28)));
}

#[test]
fn test_monthly_period_leap_february_ends_29th() {
    let y = year(d(2028, 1, 1), d(2028, 12, 31));
    let got = moms_period_containing(d(2028, 2, 10), VatPeriod::Monthly, &y).unwrap();
    assert_eq!(got, range(d(2028, 2, 1), d(2028, 2, 29)));
}

#[test]
fn test_quarterly_period_is_calendar_quarter() {
    let got = moms_period_containing(d(2025, 5, 2), VatPeriod::Quarterly, &fy2025()).unwrap();
    assert_eq!(got, range(d(2025, 4, 1), d(2025, 6, 30)));
}

#[test]
fn test_yearly_period_is_fiscal_year() {
    let y = year(d(2025, 7, 1), d(2026, 6, 30));
    let got = moms_period_containing(d(2026, 1, 10), VatPeriod::Yearly, &y).unwrap();
    assert_eq!(got, range(d(2025, 7, 1), d(2026, 6, 30)));
}

#[test]
fn test_period_date_outside_year_returns_date_outside_year() {
    let y = fy2025();
    let got = moms_period_containing(d(2026, 1, 1), VatPeriod::Monthly, &y);
    assert_eq!(
        got,
        Err(MomsError::DateOutsideYear {
            date: d(2026, 1, 1),
            year: y.id()
        })
    );
}

#[test]
fn test_all_in_year_counts() {
    let y = fy2025();
    assert_eq!(moms_periods_in_year(&y, VatPeriod::Monthly).len(), 12);
    assert_eq!(moms_periods_in_year(&y, VatPeriod::Quarterly).len(), 4);
    assert_eq!(moms_periods_in_year(&y, VatPeriod::Yearly).len(), 1);
    let broken = year(d(2025, 7, 1), d(2026, 6, 30));
    assert_eq!(
        moms_periods_in_year(&broken, VatPeriod::Quarterly),
        vec![
            range(d(2025, 7, 1), d(2025, 9, 30)),
            range(d(2025, 10, 1), d(2025, 12, 31)),
            range(d(2026, 1, 1), d(2026, 3, 31)),
            range(d(2026, 4, 1), d(2026, 6, 30)),
        ]
    );
}
