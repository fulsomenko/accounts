use super::*;
use crate::reports::{LedgerView, RrSection};
use crate::Amount;

#[test]
fn test_resultatrakning_worked_example_arets_resultat_is_9900() {
    let p = worked();
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let rr = view.resultatrakning(&p.years[0]);
    assert_eq!(rr.blocks.len(), 2);
    assert_eq!(rr.blocks[0].section, RrSection::OperatingIncome);
    assert_eq!(rr.blocks[0].total, kr("10000"));
    assert_eq!(rr.blocks[0].lines.len(), 1);
    assert_eq!(rr.blocks[0].lines[0].account, a(3001));
    assert_eq!(rr.blocks[0].lines[0].amount, kr("10000"));
    assert_eq!(rr.blocks[1].section, RrSection::OperatingExpenses);
    assert_eq!(rr.blocks[1].total, kr("-100"));
    assert_eq!(rr.blocks[1].lines[0].account, a(6570));
    assert_eq!(rr.blocks[1].lines[0].amount, kr("-100"));
    assert_eq!(rr.rorelseresultat, kr("9900"));
    assert_eq!(rr.resultat_efter_finansiella_poster, kr("9900"));
    assert_eq!(rr.resultat_fore_skatt, kr("9900"));
    assert_eq!(rr.arets_resultat, kr("9900"));
}

#[test]
fn test_resultatrakning_omits_empty_sections() {
    let p = worked();
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let rr = view.resultatrakning(&p.years[0]);
    let sections: Vec<RrSection> = rr.blocks.iter().map(|b| b.section).collect();
    assert_eq!(
        sections,
        vec![RrSection::OperatingIncome, RrSection::OperatingExpenses]
    );
}

#[test]
fn test_balansrakning_worked_example_balances_with_arets_resultat() {
    let p = worked();
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let br = view.balansrakning(d(2025, 12, 31)).expect("br");
    assert_eq!(br.assets.len(), 1);
    assert_eq!(br.assets[0].account, a(1930));
    assert_eq!(br.assets[0].amount, kr("37400"));
    assert_eq!(br.total_assets, kr("37400"));
    assert_eq!(br.equity.len(), 1);
    assert_eq!(br.equity[0].account, a(2081));
    assert_eq!(br.equity[0].amount, kr("25000"));
    assert_eq!(br.arets_resultat, kr("9900"));
    assert_eq!(br.prior_years_unbooked_result, Amount::ZERO);
    assert_eq!(br.total_equity, kr("34900"));
    assert_eq!(br.liabilities.len(), 1);
    assert_eq!(br.liabilities[0].account, a(2610));
    assert_eq!(br.liabilities[0].amount, kr("2500"));
    assert_eq!(br.total_liabilities, kr("2500"));
    assert!(br.is_balanced());
    assert_eq!(br.difference(), Amount::ZERO);
}

#[test]
fn test_balansrakning_mid_year_includes_open_receivable() {
    let p = worked();
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let br = view.balansrakning(d(2025, 3, 31)).expect("br");
    let assets: Vec<(u16, Amount)> = br
        .assets
        .iter()
        .map(|l| (l.account.get(), l.amount))
        .collect();
    assert_eq!(assets, vec![(1510, kr("12500")), (1930, kr("24900"))]);
    assert_eq!(br.total_assets, kr("37400"));
    assert_eq!(br.total_equity, kr("34900"));
    assert_eq!(br.total_liabilities, kr("2500"));
    assert!(br.is_balanced());
}

#[test]
fn test_balansrakning_empty_ledger_is_balanced_and_zero() {
    let p = crate::test_fixtures::Poster::new();
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let br = view.balansrakning(d(2025, 12, 31)).expect("br");
    assert!(br.assets.is_empty() && br.equity.is_empty() && br.liabilities.is_empty());
    assert_eq!(br.total_assets, Amount::ZERO);
    assert_eq!(br.total_equity, Amount::ZERO);
    assert!(br.is_balanced());
}
