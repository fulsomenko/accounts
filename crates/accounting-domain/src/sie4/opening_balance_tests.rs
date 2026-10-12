use super::golden_tests::{d, kr, post, worked_example, year, Spec, WorkedExample};
use super::model::{BalanceKind, Sie4Balance};
use super::to_domain_tests::{empty_store, fixture_doc, plan};
use crate::voucher::VoucherLine;
use crate::{AccountNumber, SeriesCode};

fn opening_doc() -> super::Sie4Document {
    let mut doc = fixture_doc();
    doc.vouchers.clear();
    doc.balances = [(1930, "5000.00"), (2081, "-5000.00")]
        .iter()
        .map(|(account, amount)| Sie4Balance {
            kind: BalanceKind::Ib,
            year_index: 0,
            account: *account,
            amount: kr(amount),
        })
        .collect();
    doc
}

fn store_with_2025_voucher() -> WorkedExample {
    let mut ex = worked_example();
    ex.posted.clear();
    let previous = year(2025, d(2025, 1, 1), d(2025, 12, 31));
    ex.years.insert(0, previous.clone());
    let acc = |n| AccountNumber::new(n).unwrap();
    let spec = Spec {
        series: "A",
        seq: 1,
        date: d(2025, 6, 1),
        registered: d(2025, 6, 2),
        description: "Tidigare",
        lines: vec![
            VoucherLine::debit(acc(1930), kr("3000")),
            VoucherLine::credit(acc(2081), kr("3000")),
        ],
    };
    let voucher = post(&ex, &previous, spec);
    ex.posted.push(voucher);
    ex
}

#[test]
fn test_plan_opening_balance_draft_only_for_first_year() {
    let first = plan(&opening_doc(), &empty_store()).expect("plans");
    assert_eq!(first.drafts.len(), 1);
    let draft = &first.drafts[0];
    assert_eq!(draft.series, SeriesCode::opening_balances());
    assert_eq!(draft.date, d(2026, 1, 1));
    assert_eq!(draft.description, "Ingående balanser (SIE-import)");
    let lines: Vec<_> = draft
        .lines
        .iter()
        .map(|l| (u16::from(l.account), l.debit, l.credit))
        .collect();
    let zero = crate::Amount::ZERO;
    let expected = vec![(1930, kr("5000.00"), zero), (2081, zero, kr("5000.00"))];
    assert_eq!(lines, expected);
    assert!(first
        .warnings
        .iter()
        .all(|w| !w.contains("opening balance")));
}

#[test]
fn test_plan_opening_balance_mismatch_warns_when_earlier_vouchers_exist() {
    let later = plan(&opening_doc(), &store_with_2025_voucher()).expect("plans");
    assert!(later.drafts.is_empty());
    for account in ["1930", "2081"] {
        let hits = later
            .warnings
            .iter()
            .filter(|w| w.contains("opening balance") && w.contains(account))
            .count();
        assert_eq!(hits, 1, "{account}: {:?}", later.warnings);
    }
}

#[test]
fn test_plan_opening_balance_warns_when_rows_do_not_sum_to_zero() {
    let mut doc = opening_doc();
    doc.balances[1].amount = kr("-4000.00");
    let plan = plan(&doc, &empty_store()).expect("plans");
    assert_eq!(plan.drafts.len(), 1);
    assert!(plan.warnings.iter().any(|w| w.contains("1000.00")));
}

#[test]
fn test_plan_opening_balance_none_when_file_has_no_rows() {
    let mut doc = opening_doc();
    doc.balances.clear();
    assert!(plan(&doc, &empty_store()).expect("plans").drafts.is_empty());
}
