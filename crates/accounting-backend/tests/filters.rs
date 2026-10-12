mod common;

use accounting_backend::{prepare_post, resolve_year, AuditFilter, PostedFilter};
use accounting_domain::audit::AuditKind;
use accounting_domain::{AuditEvent, SequentialIdGen};
use chrono::{TimeZone, Utc};
use common::*;

fn posted(date: chrono::NaiveDate) -> accounting_domain::voucher::PostedVoucher {
    let ledger = Ledger::new();
    let (clk, ids) = (clock(), SequentialIdGen::new());
    let inputs = ledger.inputs(None);
    let dr = draft(1, date, sale_lines());
    let year = resolve_year(&dr, &inputs).unwrap();
    prepare_post(dr, year, 0, &inputs, &meta(&clk, &ids))
        .unwrap()
        .posted
}

#[test]
fn test_posted_filter_date_bounds_are_inclusive() {
    let v = posted(d(2026, 3, 1));
    let f = |from, to| PostedFilter {
        from,
        to,
        ..Default::default()
    };
    assert!(f(Some(d(2026, 3, 1)), Some(d(2026, 3, 1))).matches(&v));
    assert!(!f(Some(d(2026, 3, 2)), None).matches(&v));
    assert!(!f(None, Some(d(2026, 2, 28))).matches(&v));
}

#[test]
fn test_posted_filter_matches_year_series_and_account() {
    let v = posted(d(2026, 3, 1));
    let by_account = |n| PostedFilter {
        account: Some(acc(n)),
        ..Default::default()
    };
    assert!(PostedFilter::default().matches(&v));
    assert!(by_account(3001).matches(&v));
    assert!(!by_account(6110).matches(&v));
    let other_year = PostedFilter {
        year: Some(year_2025().id()),
        ..Default::default()
    };
    assert!(!other_year.matches(&v));
}

#[test]
fn test_audit_filter_time_bounds_are_inclusive() {
    let (clk, ids) = (clock(), SequentialIdGen::new());
    let e = AuditEvent::new(&ids, &clk, "x", AuditKind::SettingsChanged);
    let at = Utc.with_ymd_and_hms(2026, 10, 12, 9, 0, 0).unwrap();
    let f = |from, to| AuditFilter {
        from,
        to,
        limit: None,
    };
    assert!(f(Some(at), Some(at)).matches(&e));
    assert!(!f(Some(at + chrono::Duration::seconds(1)), None).matches(&e));
    assert!(!f(None, Some(at - chrono::Duration::seconds(1))).matches(&e));
}
