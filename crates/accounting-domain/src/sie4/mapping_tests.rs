use super::golden_tests::{acc, d, gen_info, kr, post, worked_example, year, Spec, WorkedExample};
use super::{build_sie4, BalanceKind, Sie4Document};
use crate::voucher::VoucherLine;
use accounting_core::AccountingError;

fn export(ex: &WorkedExample, index: usize) -> Sie4Document {
    let id = ex.years[index].id();
    build_sie4(
        &ex.settings,
        &ex.chart,
        &ex.years,
        &ex.posted,
        id,
        &gen_info(),
    )
    .expect("build")
}

fn with_previous_year() -> WorkedExample {
    let mut ex = worked_example();
    let fy25 = year(2025, d(2025, 1, 1), d(2025, 12, 31));
    ex.years.insert(0, fy25.clone());
    let lines = vec![
        VoucherLine::debit(acc(1930), kr("500")),
        VoucherLine::credit(acc(3001), kr("500")),
    ];
    let spec = Spec {
        series: "A",
        seq: 1,
        date: d(2025, 6, 1),
        registered: d(2025, 6, 2),
        description: "Tidigare",
        lines,
    };
    let v = post(&ex, &fy25, spec);
    ex.posted.insert(0, v);
    ex
}

#[test]
fn test_build_sie4_ib_ub_only_balance_accounts_res_only_result_accounts() {
    let doc = export(&worked_example(), 0);
    for b in &doc.balances {
        match b.kind {
            BalanceKind::Res => assert!(b.account >= 3000, "{b:?}"),
            _ => assert!(b.account < 3000, "{b:?}"),
        }
    }
    assert!(doc.balances.iter().any(|b| b.kind == BalanceKind::Res));
}

#[test]
fn test_build_sie4_previous_year_emits_rar_minus_one_and_its_balances() {
    let ex = with_previous_year();
    let doc = export(&ex, 1);
    let indexes: Vec<i32> = doc.years.iter().map(|y| y.index).collect();
    assert_eq!(indexes, vec![0, -1]);
    assert_eq!(doc.years[1].start, d(2025, 1, 1));
    let previous = |kind| {
        doc.balances
            .iter()
            .any(|b| b.year_index == -1 && b.kind == kind)
    };
    assert!(previous(BalanceKind::Ub));
    assert!(previous(BalanceKind::Res));
    let res = doc
        .balances
        .iter()
        .find(|b| b.kind == BalanceKind::Res && b.year_index == 0 && b.account == 3001);
    assert_eq!(res.map(|b| b.amount), Some(-kr("10000")));
}

#[test]
fn test_build_sie4_ib_year0_equals_ub_year_minus1() {
    let doc = export(&with_previous_year(), 1);
    let ib: Vec<_> = doc
        .balances
        .iter()
        .filter(|b| b.kind == BalanceKind::Ib && b.year_index == 0)
        .collect();
    assert!(!ib.is_empty());
    for opening in ib {
        let closing = doc.balances.iter().find(|b| {
            b.kind == BalanceKind::Ub && b.year_index == -1 && b.account == opening.account
        });
        assert_eq!(closing.map(|b| b.amount), Some(opening.amount));
    }
}

#[test]
fn test_build_sie4_omits_zero_balances() {
    let doc = export(&worked_example(), 0);
    assert!(doc.balances.iter().all(|b| !b.amount.is_zero()));
    assert!(!doc.balances.iter().any(|b| b.account == 1510));
}

#[test]
fn test_build_sie4_orders_vouchers_by_series_then_seq() {
    let mut ex = worked_example();
    let fy = ex.years[0].clone();
    let lines = || {
        vec![
            VoucherLine::debit(acc(1930), kr("1")),
            VoucherLine::credit(acc(2081), kr("1")),
        ]
    };
    let b1 = Spec {
        series: "B",
        seq: 1,
        date: d(2026, 5, 1),
        registered: d(2026, 5, 2),
        description: "b",
        lines: lines(),
    };
    let v = post(&ex, &fy, b1);
    ex.posted.insert(0, v);
    ex.posted.swap(0, 2);
    let doc = export(&ex, 0);
    let order: Vec<(String, Option<u32>)> = doc
        .vouchers
        .iter()
        .map(|v| (v.series.clone(), v.number))
        .collect();
    let mut sorted = order.clone();
    sorted.sort();
    assert_eq!(order, sorted);
    assert_eq!(order.last().map(|o| o.0.as_str()), Some("B"));
}

#[test]
fn test_build_sie4_excludes_vouchers_of_other_years() {
    let ex = with_previous_year();
    let doc = export(&ex, 1);
    assert_eq!(doc.vouchers.len(), 4);
    assert!(doc.vouchers.iter().all(|v| v.date >= d(2026, 1, 1)));
    let opening = doc
        .balances
        .iter()
        .find(|b| b.kind == BalanceKind::Ib && b.account == 1930);
    assert_eq!(opening.map(|b| b.amount), Some(kr("500")));
}

#[test]
fn test_build_sie4_unknown_account_returns_validation_error() {
    let mut ex = worked_example();
    ex.chart.retain(|a| a.number != acc(6570));
    let id = ex.years[0].id();
    let err = build_sie4(
        &ex.settings,
        &ex.chart,
        &ex.years,
        &ex.posted,
        id,
        &gen_info(),
    );
    assert!(matches!(
        err,
        Err(AccountingError::SieValidationError { .. })
    ));
}

#[test]
fn test_build_sie4_writes_hyphenated_orgnr() {
    let doc = export(&worked_example(), 0);
    assert_eq!(doc.org_number.as_deref(), Some("556677-8899"));
}
