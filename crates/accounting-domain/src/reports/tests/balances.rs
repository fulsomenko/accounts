use super::*;
use crate::reports::{presented, LedgerView, ReportError};
use crate::Amount;

#[test]
fn test_presented_flips_all_but_assets() {
    assert_eq!(presented(a(1930), kr("100")), kr("100"));
    assert_eq!(presented(a(2081), kr("-25000")), kr("25000"));
    assert_eq!(presented(a(2610), kr("-2500")), kr("2500"));
    assert_eq!(presented(a(3001), kr("-10000")), kr("10000"));
    assert_eq!(presented(a(6570), kr("100")), kr("-100"));
}

#[test]
fn test_account_balances_worked_example_year_end() {
    let p = worked();
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let b = view.account_balances(d(2025, 12, 31)).expect("balances");
    let got: Vec<(u16, Amount)> = b.iter().map(|(n, v)| (n.get(), v)).collect();
    assert_eq!(
        got,
        vec![
            (1930, kr("37400")),
            (2081, kr("-25000")),
            (2610, kr("-2500")),
            (3001, kr("-10000")),
            (6570, kr("100")),
        ]
    );
    assert_eq!(b.total(), Amount::ZERO);
}

#[test]
fn test_account_balances_excludes_vouchers_after_as_of() {
    let p = worked();
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let b = view.account_balances(d(2025, 3, 31)).expect("balances");
    assert_eq!(b.get(a(1510)), kr("12500"));
    assert_eq!(b.get(a(1930)), kr("24900"));
}

#[test]
fn test_account_balances_date_outside_years_returns_no_fiscal_year() {
    let p = worked();
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let err = view.account_balances(d(2024, 6, 30)).expect_err("no year");
    assert_eq!(
        err,
        ReportError::NoFiscalYear {
            date: d(2024, 6, 30)
        }
    );
}

#[test]
fn test_account_balances_omits_zero_accounts() {
    let p = worked();
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let b = view.account_balances(d(2025, 12, 31)).expect("balances");
    assert!(b.iter().all(|(n, _)| n != a(1510)));
    assert_eq!(b.get(a(1510)), Amount::ZERO);
}
