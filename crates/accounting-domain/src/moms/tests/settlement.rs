use super::{cr, dr, moms_example, purchase_sweden, q1, q2, view, worked};
use crate::chart::Account;
use crate::codes::SeriesCode;
use crate::ids::VoucherId;
use crate::test_fixtures::{acc, d, kr};
use crate::VatCode;

fn settle(
    p: &crate::test_fixtures::Poster,
    range: crate::reports::DateRange,
) -> Option<crate::voucher::DraftVoucher> {
    let dec = view(p).momsdeklaration(range).unwrap();
    dec.settlement_voucher(VoucherId::generate(&p.ids), SeriesCode::default(), &p.clock)
}

#[test]
fn test_settlement_worked_example_q1_moves_2610_to_2650() {
    let p = worked();
    let v = settle(&p, q1()).unwrap();
    assert_eq!(v.date, d(2025, 3, 31));
    assert_eq!(v.series, SeriesCode::default());
    assert_eq!(v.lines, vec![dr(2610, "2500"), cr(2650, "2500")]);
    assert_eq!(v.description, "Momsredovisning 2025-01-01..2025-03-31");
}

#[test]
fn test_settlement_extended_q1_exact_lines() {
    let p = moms_example();
    let v = settle(&p, q1()).unwrap();
    assert_eq!(
        v.lines,
        vec![
            dr(2610, "2500"),
            dr(2614, "250"),
            cr(2640, "200"),
            cr(2645, "250"),
            cr(2650, "2300"),
        ]
    );
}

#[test]
fn test_settlement_refund_period_debits_1650() {
    let mut p = worked();
    purchase_sweden(&mut p, d(2025, 5, 5));
    let v = settle(&p, q2()).unwrap();
    assert_eq!(v.lines, vec![cr(2640, "200"), dr(1650, "200")]);
}

#[test]
fn test_settlement_ore_difference_goes_to_3740() {
    let mut p = worked();
    p.post_lines(
        d(2025, 5, 5),
        "Sale",
        vec![
            dr(1510, "1250.50"),
            cr(3001, "1000").with_vat_code(VatCode::Out25),
            cr(2610, "250.50"),
        ],
    )
    .unwrap();
    let v = settle(&p, q2()).unwrap();
    assert_eq!(
        v.lines,
        vec![dr(2610, "250.50"), cr(2650, "250"), cr(3740, "0.50")]
    );
}

#[test]
fn test_settlement_empty_period_returns_none() {
    let p = worked();
    assert!(settle(&p, q2()).is_none());
}

#[test]
fn test_settlement_posted_leaves_declaration_unchanged() {
    let mut p = worked();
    let before = view(&p).momsdeklaration(q1()).unwrap();
    let draft = settle(&p, q1()).unwrap();
    p.post(draft).unwrap();
    let after = view(&p).momsdeklaration(q1()).unwrap();
    assert_eq!(before, after);
    let balances = view(&p).account_balances(d(2025, 3, 31)).unwrap();
    assert_eq!(balances.get(acc(2610)), kr("0"));
    assert_eq!(balances.get(acc(2650)), kr("-2500"));
}

#[test]
fn test_reconciliation_worked_example_q1_is_reconciled() {
    let p = worked();
    let rec = view(&p).momsdeklaration(q1()).unwrap().reconciliation();
    assert!(rec.is_reconciled());
    assert_eq!(rec.difference, kr("0"));
}

#[test]
fn test_reconciliation_flags_unmapped_26xx_account() {
    let mut p = worked();
    p.accounts.push(
        Account::new(acc(2611), "Utgående moms")
            .unwrap()
            .with_vat_box(None),
    );
    p.post_lines(
        d(2025, 3, 20),
        "Sale",
        vec![
            dr(1510, "125"),
            cr(3001, "100").with_vat_code(VatCode::Out25),
            cr(2611, "25"),
        ],
    )
    .unwrap();
    let dec = view(&p).momsdeklaration(q1()).unwrap();
    let rec = dec.reconciliation();
    assert_eq!(rec.box_49, kr("2500"));
    assert_eq!(rec.vat_range_net, kr("2525"));
    assert_eq!(rec.difference, kr("25"));
    assert_eq!(rec.unmapped_vat_accounts, vec![acc(2611)]);
    assert!(!rec.is_reconciled());
}
