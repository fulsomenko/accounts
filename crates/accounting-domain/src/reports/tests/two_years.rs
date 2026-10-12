use super::*;
use crate::reports::{LedgerView, RrSection};
use crate::{AccountClass, Amount};

#[test]
fn test_balance_sheet_accounts_cumulate_across_years() {
    let p = two_years(true);
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let b = view.account_balances(d(2026, 6, 30)).expect("balances");
    let got: Vec<(u16, Amount)> = b.iter().map(|(n, v)| (n.get(), v)).collect();
    assert_eq!(
        got,
        vec![
            (1930, kr("37350")),
            (2081, kr("-25000")),
            (2099, kr("-9900")),
            (2610, kr("-2500")),
            (6570, kr("50")),
        ]
    );
    assert_eq!(b.get(a(3001)), Amount::ZERO);
    assert_eq!(b.get(a(8999)), Amount::ZERO);
}

#[test]
fn test_opening_balances_fy2026_equal_fy2025_closing_for_balance_accounts() {
    let p = two_years(true);
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let ib = view.opening_balances(&p.years[1]);
    let got: Vec<(u16, Amount)> = ib.iter().map(|(n, v)| (n.get(), v)).collect();
    assert_eq!(
        got,
        vec![
            (1930, kr("37400")),
            (2081, kr("-25000")),
            (2099, kr("-9900")),
            (2610, kr("-2500")),
        ]
    );
    assert_eq!(ib.total(), Amount::ZERO);
    let closing = view.account_balances(d(2025, 12, 31)).expect("balances");
    let expected: Vec<(u16, Amount)> = closing
        .iter()
        .filter(|(n, _)| n.class().is_balance_account())
        .map(|(n, v)| (n.get(), v))
        .collect();
    assert_eq!(got, expected);
    assert!(ib.iter().all(|(n, _)| n.class() != AccountClass::Expense));
}

#[test]
fn test_balansrakning_second_year_after_result_booked() {
    let p = two_years(true);
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let br = view.balansrakning(d(2026, 6, 30)).expect("br");
    assert_eq!(br.total_assets, kr("37350"));
    let eq: Vec<(u16, Amount)> = br
        .equity
        .iter()
        .map(|l| (l.account.get(), l.amount))
        .collect();
    assert_eq!(eq, vec![(2081, kr("25000")), (2099, kr("9900"))]);
    assert_eq!(br.arets_resultat, kr("-50"));
    assert_eq!(br.prior_years_unbooked_result, Amount::ZERO);
    assert_eq!(br.total_equity, kr("34850"));
    assert_eq!(br.total_liabilities, kr("2500"));
    assert!(br.is_balanced());
}

#[test]
fn test_balansrakning_second_year_without_result_voucher_shows_prior_unbooked() {
    let p = two_years(false);
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let br = view.balansrakning(d(2026, 6, 30)).expect("br");
    let eq: Vec<(u16, Amount)> = br
        .equity
        .iter()
        .map(|l| (l.account.get(), l.amount))
        .collect();
    assert_eq!(eq, vec![(2081, kr("25000"))]);
    assert_eq!(br.prior_years_unbooked_result, kr("9900"));
    assert_eq!(br.arets_resultat, kr("-50"));
    assert_eq!(br.total_equity, kr("34850"));
    assert!(br.is_balanced());
}

#[test]
fn test_resultatrakning_excludes_8999_after_year_close() {
    let p = two_years(true);
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let rr = view.resultatrakning(&p.years[0]);
    assert_eq!(rr.arets_resultat, kr("9900"));
    assert!(rr
        .blocks
        .iter()
        .flat_map(|b| &b.lines)
        .all(|l| l.account != a(8999)));
    assert!(rr.blocks.iter().all(|b| b.section != RrSection::Tax));
}

#[test]
fn test_saldobalans_fy2026_opening_column_equals_ib() {
    let p = two_years(true);
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let sb = view.saldobalans(&p.years[1]);
    let ib = view.opening_balances(&p.years[1]);
    for row in &sb.rows {
        assert_eq!(row.opening, ib.get(row.account));
    }
    let r1930 = sb.rows.iter().find(|r| r.account == a(1930)).expect("1930");
    assert_eq!(r1930.opening, kr("37400"));
    assert_eq!(r1930.closing, kr("37350"));
}
