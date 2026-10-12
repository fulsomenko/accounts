use super::{cr, dr, worked, year_end_balances};
use crate::closing::{closing_vouchers, ClosingError};
use crate::codes::SeriesCode;
use crate::test_fixtures::{acc, d, kr, Poster};
use crate::voucher::DraftVoucher;

fn generate(p: &Poster, tax: Option<&str>) -> Result<Vec<DraftVoucher>, ClosingError> {
    let balances = year_end_balances(p);
    closing_vouchers(
        &p.years[0],
        &balances,
        tax.map(kr),
        &SeriesCode::default(),
        &p.ids,
        &p.clock,
    )
}

#[test]
fn test_closing_profit_books_8999_debit_2099_credit() {
    let drafts = generate(&worked(), None).unwrap();
    assert_eq!(drafts.len(), 1);
    assert_eq!(drafts[0].lines, vec![dr(8999, "9900"), cr(2099, "9900")]);
    assert_eq!(drafts[0].date, d(2025, 12, 31));
    assert_eq!(drafts[0].series, SeriesCode::default());
    assert_eq!(drafts[0].description, "Årets resultat");
}

#[test]
fn test_closing_with_tax_books_tax_then_result_after_tax() {
    let drafts = generate(&worked(), Some("2000")).unwrap();
    assert_eq!(drafts.len(), 2);
    assert_eq!(drafts[0].description, "Årets skatt");
    assert_eq!(drafts[0].lines, vec![dr(8910, "2000"), cr(2510, "2000")]);
    assert_eq!(drafts[1].lines, vec![dr(8999, "7900"), cr(2099, "7900")]);
    assert_ne!(drafts[0].id, drafts[1].id);
}

#[test]
fn test_closing_loss_books_2099_debit_8999_credit() {
    let mut p = Poster::new();
    p.post_lines(
        d(2025, 1, 10),
        "Kapital",
        vec![dr(1930, "25000"), cr(2081, "25000")],
    )
    .unwrap();
    p.post_lines(
        d(2025, 2, 1),
        "Bankavgift",
        vec![dr(6570, "100"), cr(1930, "100")],
    )
    .unwrap();
    let drafts = generate(&p, None).unwrap();
    assert_eq!(drafts.len(), 1);
    assert_eq!(drafts[0].lines, vec![dr(2099, "100"), cr(8999, "100")]);
}

#[test]
fn test_closing_zero_result_returns_no_vouchers() {
    let mut p = Poster::new();
    p.post_lines(
        d(2025, 1, 10),
        "Kapital",
        vec![dr(1930, "25000"), cr(2081, "25000")],
    )
    .unwrap();
    assert!(generate(&p, None).unwrap().is_empty());
    assert!(generate(&p, Some("0")).unwrap().is_empty());
}

#[test]
fn test_closing_negative_tax_returns_negative_tax() {
    let err = generate(&worked(), Some("-1")).unwrap_err();
    assert_eq!(err, ClosingError::NegativeTax { tax: kr("-1") });
}

#[test]
fn test_closing_balances_not_at_year_end_returns_balances_not_at_year_end() {
    let p = worked();
    let balances = super::view(&p).account_balances(d(2025, 6, 30)).unwrap();
    let err = closing_vouchers(
        &p.years[0],
        &balances,
        None,
        &SeriesCode::default(),
        &p.ids,
        &p.clock,
    )
    .unwrap_err();
    assert_eq!(
        err,
        ClosingError::BalancesNotAtYearEnd {
            as_of: d(2025, 6, 30),
            year: p.years[0].id(),
            year_end: d(2025, 12, 31),
        }
    );
}

#[test]
fn test_closing_balances_with_8999_returns_result_already_booked() {
    let mut p = worked();
    p.post_lines(
        d(2025, 12, 31),
        "Manuellt",
        vec![dr(8999, "9900"), cr(2099, "9900")],
    )
    .unwrap();
    let err = generate(&p, None).unwrap_err();
    assert_eq!(
        err,
        ClosingError::ResultAlreadyBooked { account: acc(8999) }
    );
}

#[test]
fn test_closing_drafts_pass_structure_check() {
    for draft in generate(&worked(), Some("2000")).unwrap() {
        draft.check_structure().unwrap();
    }
}
