use crate::period::NotPostable;
use crate::test_fixtures::*;
use crate::voucher::*;
use crate::{Clock, FiscalYearId, SeriesCode};
use accounting_core::AccountingError;
use uuid::Uuid;

pub(super) fn dr(n: u16, a: &str) -> VoucherLine {
    VoucherLine::debit(acc(n), kr(a))
}

pub(super) fn cr(n: u16, a: &str) -> VoucherLine {
    VoucherLine::credit(acc(n), kr(a))
}

fn two(a: &str) -> Vec<VoucherLine> {
    vec![dr(1930, a), cr(2081, a)]
}

fn err(r: Result<PostedVoucher, VoucherError>) -> VoucherError {
    r.expect_err("expected a posting error")
}

fn post_with(
    lines: Vec<VoucherLine>,
    text: &str,
    date: chrono::NaiveDate,
) -> Result<PostedVoucher, VoucherError> {
    Poster::new().post_lines(date, text, lines)
}

#[test]
fn test_post_balanced_two_line_voucher_returns_posted_with_number() {
    let mut p = Poster::new();
    let v = p.post_lines(d(2025, 1, 10), "Insats", two("100")).unwrap();
    assert_eq!(v.number().series, SeriesCode::default());
    assert_eq!(v.number().year, fy2025().id());
    assert_eq!(v.number().seq, 1);
    assert_eq!(v.registered_at(), clock().now());
    assert_eq!(v.posted_by(), "max");
    assert_eq!(v.total(), kr("100"));
}

#[test]
fn test_post_single_line_returns_too_few_lines() {
    let e = err(post_with(vec![dr(1930, "100")], "x", d(2025, 1, 10)));
    assert_eq!(e, VoucherError::TooFewLines { count: 1 });
}

#[test]
fn test_post_unbalanced_returns_unbalanced_with_both_sums() {
    let e = err(post_with(
        vec![dr(1930, "100"), cr(2081, "90")],
        "x",
        d(2025, 1, 10),
    ));
    assert_eq!(
        e,
        VoucherError::Unbalanced {
            debit: kr("100"),
            credit: kr("90")
        }
    );
}

#[test]
fn test_post_line_with_debit_and_credit_returns_both_sides() {
    let both = VoucherLine {
        debit: kr("50"),
        credit: kr("50"),
        ..dr(2081, "50")
    };
    let e = err(post_with(vec![dr(1930, "50"), both], "x", d(2025, 1, 10)));
    assert_eq!(e, VoucherError::BothSides { line: 1 });
}

#[test]
fn test_post_negative_debit_returns_negative_amount() {
    let e = err(post_with(
        vec![dr(1930, "-100"), cr(2081, "-100")],
        "x",
        d(2025, 1, 10),
    ));
    assert_eq!(e, VoucherError::NegativeAmount { line: 0 });
}

#[test]
fn test_post_zero_line_returns_zero_line() {
    let lines = vec![dr(1930, "100"), cr(2081, "100"), dr(6570, "0")];
    let e = err(post_with(lines, "x", d(2025, 1, 10)));
    assert_eq!(e, VoucherError::ZeroLine { line: 2 });
}

#[test]
fn test_post_unknown_account_returns_unknown_account() {
    let e = err(post_with(
        vec![dr(1999, "100"), cr(2081, "100")],
        "x",
        d(2025, 1, 10),
    ));
    assert_eq!(
        e,
        VoucherError::UnknownAccount {
            line: 0,
            account: acc(1999)
        }
    );
}

#[test]
fn test_post_inactive_account_returns_inactive_account() {
    let e = err(post_with(
        vec![dr(1940, "100"), cr(2081, "100")],
        "x",
        d(2025, 1, 10),
    ));
    assert_eq!(
        e,
        VoucherError::InactiveAccount {
            line: 0,
            account: acc(1940)
        }
    );
}

#[test]
fn test_post_empty_description_returns_empty_description() {
    let e = err(post_with(two("100"), "   ", d(2025, 1, 10)));
    assert_eq!(e, VoucherError::EmptyDescription);
}

#[test]
fn test_post_empty_posted_by_returns_empty_posted_by() {
    let p = Poster::new();
    let draft = p.draft(d(2025, 1, 10), "x", two("100"));
    let number = VoucherNumber {
        series: draft.series.clone(),
        year: fy2025().id(),
        seq: 1,
    };
    let check = PostingCheck {
        accounts: &p.accounts,
        years: &p.years,
        settings: &p.settings,
        storno_original: None,
    };
    let e = draft.post(number, &check, &p.clock, " ").unwrap_err();
    assert_eq!(e, VoucherError::EmptyPostedBy);
}

#[test]
fn test_post_date_outside_any_year_returns_date_not_postable() {
    let e = err(post_with(two("100"), "x", d(2024, 12, 31)));
    assert!(matches!(
        e,
        VoucherError::DateNotPostable(NotPostable::NoFiscalYear { .. })
    ));
}

#[test]
fn test_post_date_in_closed_year_returns_date_not_postable() {
    let mut p = Poster::new();
    p.years = vec![closed(&fy2025()), fy2026()];
    let e = err(p.post_lines(d(2025, 1, 10), "x", two("100")));
    assert!(matches!(
        e,
        VoucherError::DateNotPostable(NotPostable::YearClosed { .. })
    ));
}

#[test]
fn test_post_date_on_locked_through_returns_date_not_postable() {
    let mut p = Poster::new();
    p.settings.lock_through(d(2025, 3, 31)).expect("lock");
    let e = err(p.post_lines(d(2025, 3, 31), "x", two("100")));
    assert!(matches!(
        e,
        VoucherError::DateNotPostable(NotPostable::PeriodLocked { .. })
    ));
    assert!(p.post_lines(d(2025, 4, 1), "x", two("100")).is_ok());
}

fn post_numbered(number: impl FnOnce(&DraftVoucher) -> VoucherNumber) -> VoucherError {
    let p = Poster::new();
    let draft = p.draft(d(2025, 1, 10), "x", two("100"));
    let number = number(&draft);
    let check = PostingCheck {
        accounts: &p.accounts,
        years: &p.years,
        settings: &p.settings,
        storno_original: None,
    };
    draft.post(number, &check, &p.clock, "max").unwrap_err()
}

#[test]
fn test_post_number_with_other_series_returns_series_mismatch() {
    let e = post_numbered(|_| VoucherNumber {
        series: SeriesCode::new("B").unwrap(),
        year: fy2025().id(),
        seq: 1,
    });
    assert_eq!(
        e,
        VoucherError::SeriesMismatch {
            expected: SeriesCode::default(),
            got: SeriesCode::new("B").unwrap()
        }
    );
}

#[test]
fn test_post_number_with_other_year_returns_year_mismatch() {
    let e = post_numbered(|d| VoucherNumber {
        series: d.series.clone(),
        year: fy2026().id(),
        seq: 1,
    });
    assert_eq!(
        e,
        VoucherError::YearMismatch {
            expected: fy2025().id(),
            got: fy2026().id()
        }
    );
}

#[test]
fn test_post_number_seq_zero_returns_zero_sequence() {
    let e = post_numbered(|d| VoucherNumber {
        series: d.series.clone(),
        year: fy2025().id(),
        seq: 0,
    });
    assert_eq!(e, VoucherError::ZeroSequence);
}

#[test]
fn test_validate_failure_does_not_consume_number() {
    let mut p = Poster::new();
    assert!(p
        .post_lines(d(2025, 1, 10), "bad", vec![dr(1930, "100")])
        .is_err());
    let v = p.post_lines(d(2025, 1, 10), "ok", two("100")).unwrap();
    assert_eq!(v.number().seq, 1);
}

#[test]
fn test_validate_returns_year_containing_date() {
    let p = Poster::new();
    let draft = p.draft(d(2026, 2, 1), "x", two("100"));
    let check = PostingCheck {
        accounts: &p.accounts,
        years: &p.years,
        settings: &p.settings,
        storno_original: None,
    };
    assert_eq!(draft.validate(&check).unwrap(), fy2026().id());
}

#[test]
fn test_voucher_number_display_is_series_then_seq() {
    let n = VoucherNumber {
        series: SeriesCode::default(),
        year: FiscalYearId::from(Uuid::from_u128(1)),
        seq: 12,
    };
    assert_eq!(n.to_string(), "A12");
}

#[test]
fn test_voucher_error_converts_into_accounting_error_invalid_input() {
    let e = AccountingError::from(VoucherError::TooFewLines { count: 1 });
    match e {
        AccountingError::InvalidInput { message } => assert!(message.contains("at least 2 lines")),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn test_worked_example_posts_four_vouchers_numbered_a1_to_a4() {
    let (poster, vouchers) = worked_example();
    assert_eq!(poster.posted(), vouchers.as_slice());
    let seqs: Vec<u32> = vouchers.iter().map(|v| v.number().seq).collect();
    assert_eq!(seqs, vec![1, 2, 3, 4]);
    assert!(vouchers.iter().all(|v| v.number().year == fy2025().id()));
}
