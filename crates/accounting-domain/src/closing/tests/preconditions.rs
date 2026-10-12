use super::{cr, dr, view, worked};
use crate::closing::{year_close_preconditions, ClosingError};
use crate::period::NotPostable;
use crate::test_fixtures::{acc, closed, d, fy2025, fy2026, Poster};
use crate::voucher::DraftVoucher;

fn run(
    p: &Poster,
    year: &crate::period::FiscalYear,
    drafts: &[DraftVoucher],
) -> Result<(), ClosingError> {
    year_close_preconditions(&view(p), year, drafts, &p.settings)
}

fn draft_on(p: &Poster, date: chrono::NaiveDate) -> DraftVoucher {
    p.draft(date, "Utkast", vec![dr(1930, "1"), cr(2081, "1")])
}

#[test]
fn test_preconditions_ok_on_worked_example() {
    let p = worked();
    assert_eq!(run(&p, &p.years[0], &[]), Ok(()));
}

#[test]
fn test_preconditions_closed_year_returns_year_not_open() {
    let mut p = worked();
    p.years = vec![closed(&fy2025()), fy2026()];
    let err = run(&p, &p.years[0], &[]).unwrap_err();
    assert_eq!(
        err,
        ClosingError::YearNotOpen {
            year: fy2025().id()
        }
    );
}

#[test]
fn test_preconditions_earlier_open_year_returns_earlier_year_open() {
    let p = worked();
    let err = run(&p, &p.years[1], &[]).unwrap_err();
    assert_eq!(
        err,
        ClosingError::EarlierYearOpen {
            year: fy2025().id()
        }
    );
}

#[test]
fn test_preconditions_draft_in_year_returns_drafts_in_year() {
    let p = worked();
    let inside = draft_on(&p, d(2025, 6, 1));
    let outside = draft_on(&p, d(2026, 1, 5));
    let err = run(&p, &p.years[0], &[inside, outside.clone()]).unwrap_err();
    assert_eq!(err, ClosingError::DraftsInYear { count: 1 });
    assert_eq!(run(&p, &p.years[0], &[outside]), Ok(()));
}

#[test]
fn test_preconditions_result_already_booked_returns_error() {
    let mut p = worked();
    p.post_lines(
        d(2025, 12, 31),
        "Manuellt",
        vec![dr(8999, "9900"), cr(2099, "9900")],
    )
    .unwrap();
    let err = run(&p, &p.years[0], &[]).unwrap_err();
    assert_eq!(
        err,
        ClosingError::ResultAlreadyBooked { account: acc(8999) }
    );
}

#[test]
fn test_preconditions_year_end_locked_returns_year_end_not_postable() {
    let mut p = worked();
    p.settings.lock_through(d(2025, 12, 31)).unwrap();
    let err = run(&p, &p.years[0], &[]).unwrap_err();
    assert!(matches!(
        err,
        ClosingError::YearEndNotPostable {
            source: NotPostable::PeriodLocked { .. }
        }
    ));
}

#[test]
fn test_preconditions_order_reports_year_not_open_before_drafts() {
    let mut p = worked();
    p.years = vec![closed(&fy2025()), fy2026()];
    let drafts = [draft_on(&p, d(2025, 6, 1))];
    let err = run(&p, &p.years[0], &drafts).unwrap_err();
    assert_eq!(
        err,
        ClosingError::YearNotOpen {
            year: fy2025().id()
        }
    );
}

#[test]
fn test_preconditions_missing_2099_returns_closing_account_missing() {
    let mut p = worked();
    p.accounts.retain(|a| a.number != acc(2099));
    let err = run(&p, &p.years[0], &[]).unwrap_err();
    assert_eq!(err, ClosingError::ClosingAccountMissing { number: 2099 });
}

#[test]
fn test_preconditions_inactive_8999_returns_closing_account_missing() {
    let mut p = worked();
    p.accounts
        .iter_mut()
        .filter(|a| a.number == acc(8999))
        .for_each(|a| a.deactivate());
    let err = run(&p, &p.years[0], &[]).unwrap_err();
    assert_eq!(err, ClosingError::ClosingAccountMissing { number: 8999 });
}
