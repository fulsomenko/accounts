use super::{view, worked, year_end_balances};
use crate::closing::{closing_vouchers, year_close_preconditions, ClosingError};
use crate::codes::SeriesCode;
use crate::test_fixtures::{acc, d, kr, Poster};

fn close(p: &mut Poster, tax: Option<&str>) {
    let balances = year_end_balances(p);
    let drafts = closing_vouchers(
        &p.years[0],
        &balances,
        tax.map(kr),
        &SeriesCode::default(),
        &p.ids,
        &p.clock,
    )
    .unwrap();
    for draft in drafts {
        p.post(draft).unwrap();
    }
}

#[test]
fn test_closing_then_next_year_opening_2099_equals_result_and_result_accounts_zero() {
    let mut p = worked();
    close(&mut p, None);
    let v = view(&p);
    let opening = v.opening_balances(&p.years[1]);
    assert_eq!(opening.get(acc(2099)), kr("-9900"));
    assert_eq!(opening.get(acc(1930)), kr("37400"));
    assert_eq!(opening.get(acc(2081)), kr("-25000"));
    assert_eq!(opening.get(acc(2610)), kr("-2500"));
    assert!(opening.total().is_zero());
    let start = v.account_balances(d(2026, 1, 1)).unwrap();
    assert!(start.iter().all(|(n, _)| n.class().is_balance_account()));
    let br = v.balansrakning(d(2026, 1, 1)).unwrap();
    assert!(br.prior_years_unbooked_result.is_zero());
    assert_eq!(br.total_equity, kr("34900"));
    assert_eq!(br.total_assets, kr("37400"));
    let rr = v.resultatrakning(&p.years[0]);
    assert_eq!(-opening.get(acc(2099)), rr.arets_resultat);
}

#[test]
fn test_closing_with_tax_opening_balances_include_2510_and_sum_to_zero() {
    let mut p = worked();
    close(&mut p, Some("2000"));
    let opening = view(&p).opening_balances(&p.years[1]);
    assert_eq!(opening.get(acc(2099)), kr("-7900"));
    assert_eq!(opening.get(acc(2510)), kr("-2000"));
    assert!(opening.total().is_zero());
}

#[test]
fn test_closing_keeps_resultatrakning_at_9900_and_zeroes_br_arets_resultat() {
    let mut p = worked();
    close(&mut p, None);
    let v = view(&p);
    let rr = v.resultatrakning(&p.years[0]);
    assert_eq!(rr.arets_resultat, kr("9900"));
    let br = v.balansrakning(d(2025, 12, 31)).unwrap();
    assert!(br.arets_resultat.is_zero());
    assert!(br
        .equity
        .iter()
        .any(|l| l.account == acc(2099) && l.amount == kr("9900")));
}

#[test]
fn test_closing_twice_is_rejected_by_preconditions() {
    let mut p = worked();
    close(&mut p, None);
    let err = year_close_preconditions(&view(&p), &p.years[0], &[], &p.settings).unwrap_err();
    assert_eq!(
        err,
        ClosingError::ResultAlreadyBooked { account: acc(8999) }
    );
}

#[test]
fn test_without_closing_next_year_shows_prior_unbooked_result() {
    let p = worked();
    let v = view(&p);
    assert!(v.opening_balances(&p.years[1]).get(acc(2099)).is_zero());
    let br = v.balansrakning(d(2026, 1, 1)).unwrap();
    assert_eq!(br.prior_years_unbooked_result, kr("9900"));
}
