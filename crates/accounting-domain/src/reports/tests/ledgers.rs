use super::*;
use crate::reports::{DateRange, LedgerView, ReportError};
use crate::{Amount, SeriesCode};

fn range(from: (i32, u32, u32), to: (i32, u32, u32)) -> DateRange {
    DateRange::new(d(from.0, from.1, from.2), d(to.0, to.1, to.2)).expect("range")
}

#[test]
fn test_saldobalans_worked_example_rows_and_totals() {
    let p = worked();
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let sb = view.saldobalans(&p.years[0]);
    let rows: Vec<(u16, Amount, Amount, Amount, Amount)> = sb
        .rows
        .iter()
        .map(|r| (r.account.get(), r.opening, r.debit, r.credit, r.closing))
        .collect();
    let z = Amount::ZERO;
    assert_eq!(
        rows,
        vec![
            (1510, z, kr("12500"), kr("12500"), z),
            (1930, z, kr("37500"), kr("100"), kr("37400")),
            (2081, z, z, kr("25000"), kr("-25000")),
            (2610, z, z, kr("2500"), kr("-2500")),
            (3001, z, z, kr("10000"), kr("-10000")),
            (6570, z, kr("100"), z, kr("100")),
        ]
    );
    assert_eq!(sb.total_debit, kr("50100"));
    assert_eq!(sb.total_credit, kr("50100"));
}

#[test]
fn test_saldobalans_closing_sum_is_zero_in_first_year() {
    let p = worked();
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let sb = view.saldobalans(&p.years[0]);
    let sum: Amount = sb.rows.iter().map(|r| r.closing).sum();
    assert_eq!(sum, Amount::ZERO);
}

#[test]
fn test_huvudbok_1930_running_balance() {
    let p = worked();
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let hb = view
        .huvudbok(a(1930), range((2025, 1, 1), (2025, 12, 31)))
        .expect("huvudbok");
    assert_eq!(hb.opening, Amount::ZERO);
    let rows: Vec<(String, Amount, Amount, Amount)> = hb
        .rows
        .iter()
        .map(|r| (r.number.to_string(), r.debit, r.credit, r.balance))
        .collect();
    let z = Amount::ZERO;
    assert_eq!(
        rows,
        vec![
            ("A1".to_string(), kr("25000"), z, kr("25000")),
            ("A2".to_string(), z, kr("100"), kr("24900")),
            ("A4".to_string(), kr("12500"), z, kr("37400")),
        ]
    );
    assert_eq!(hb.closing, kr("37400"));
    assert_eq!(hb.rows[0].text, "Aktiekapital inbetalt");
}

#[test]
fn test_huvudbok_range_spanning_two_years_returns_range_spans_years() {
    let p = two_years(true);
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let r = range((2025, 12, 1), (2026, 1, 31));
    let err = view.huvudbok(a(1930), r).expect_err("spans");
    assert_eq!(
        err,
        ReportError::RangeSpansYears {
            start: r.start,
            end: r.end
        }
    );
}

#[test]
fn test_huvudbok_unknown_account_returns_unknown_account() {
    let p = worked();
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let err = view
        .huvudbok(a(1999), range((2025, 1, 1), (2025, 12, 31)))
        .expect_err("unknown");
    assert_eq!(err, ReportError::UnknownAccount { account: a(1999) });
}

#[test]
fn test_huvudbok_result_account_opening_resets_at_year_start() {
    let p = two_years(true);
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let hb = view
        .huvudbok(a(6570), range((2026, 1, 1), (2026, 12, 31)))
        .expect("huvudbok");
    assert_eq!(hb.opening, Amount::ZERO);
    assert_eq!(hb.closing, kr("50"));
}

fn numbers(vs: Vec<&crate::voucher::PostedVoucher>) -> Vec<String> {
    vs.iter().map(|v| v.number().to_string()).collect()
}

#[test]
fn test_grundbok_q1_lists_a1_a2_a3_in_registration_order() {
    let p = worked();
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let got = numbers(view.grundbok(range((2025, 1, 1), (2025, 3, 31))));
    assert_eq!(got, vec!["A1", "A2", "A3"]);
}

#[test]
fn test_grundbok_orders_by_registration_not_by_date() {
    let mut p = two_years(true);
    p.post_lines(d(2025, 1, 5), "Porto", vec![dr(6540, "50"), cr(1930, "50")])
        .expect("porto");
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let got = numbers(view.grundbok(range((2025, 1, 1), (2025, 3, 31))));
    assert_eq!(got, vec!["A1", "A2", "A3", "A6"]);
}

#[test]
fn test_verifikationslista_filters_year_and_series() {
    let p = worked();
    let view = LedgerView::new(p.posted(), &p.accounts, &p.years);
    let a_series = SeriesCode::new("A").expect("series");
    let ib = SeriesCode::new("IB").expect("series");
    let y25 = p.years[0].id();
    assert_eq!(view.verifikationslista(y25, Some(&a_series)).len(), 4);
    assert_eq!(view.verifikationslista(y25, Some(&ib)).len(), 0);
    assert_eq!(view.verifikationslista(y25, None).len(), 4);

    let p2 = two_years(true);
    let v2 = LedgerView::new(p2.posted(), &p2.accounts, &p2.years);
    assert_eq!(v2.verifikationslista(y25, Some(&a_series)).len(), 5);
    let only_2026 = v2.verifikationslista(p2.years[1].id(), None);
    assert_eq!(numbers(only_2026), vec!["A1"]);
    assert_eq!(only_2026_date(&v2, &p2), d(2026, 1, 20));
}

fn only_2026_date(view: &LedgerView<'_>, p: &crate::test_fixtures::Poster) -> chrono::NaiveDate {
    view.verifikationslista(p.years[1].id(), None)[0].date()
}
