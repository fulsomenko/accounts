mod common;

use accounting_backend::{
    check_close, ensure_closing_year, prepare_post, resolve_year, year_closed_event,
    CloseYearRequest,
};
use accounting_core::AccountingError;
use accounting_domain::audit::AuditKind;
use accounting_domain::voucher::{PostedVoucher, VoucherError, VoucherLine};
use accounting_domain::{FiscalYearId, SequentialIdGen};
use common::*;
use uuid::Uuid;

fn vid(n: u128) -> accounting_domain::VoucherId {
    accounting_domain::VoucherId::from(Uuid::from_u128(n))
}

fn post_plain(ledger: &Ledger, id: u128, date: chrono::NaiveDate, seq: u32) -> PostedVoucher {
    let ids = SequentialIdGen::new();
    let clk = clock();
    let inputs = ledger.inputs(None);
    let dr = draft(id, date, sale_lines());
    let year = resolve_year(&dr, &inputs).unwrap();
    prepare_post(dr, year, seq - 1, &inputs, &meta(&clk, &ids))
        .unwrap()
        .posted
}

#[test]
fn test_prepare_post_storno_allocates_next_seq_and_events_carry_that_number() {
    let ledger = Ledger::new();
    let original = post_plain(&ledger, 1, d(2026, 3, 1), 4);
    let clk = clock();
    let ids = SequentialIdGen::starting_at(100);
    let storno = original.storno(vid(2), d(2026, 3, 2), &clk).unwrap();
    let inputs = ledger.inputs(Some(&original));
    let year = resolve_year(&storno, &inputs).unwrap();

    let prepared = prepare_post(storno, year, 4, &inputs, &meta(&clk, &ids)).unwrap();

    assert_eq!(prepared.posted.number().seq, 5);
    let updated = prepared.updated_original.expect("original updated");
    assert_eq!(updated.stornoed_by(), Some(prepared.posted.id()));
    assert_eq!(prepared.events.len(), 2);
    assert_eq!(
        prepared.events[0].kind,
        AuditKind::VoucherPosted {
            id: prepared.posted.id(),
            number: prepared.posted.number().clone()
        }
    );
    assert_eq!(
        prepared.events[1].kind,
        AuditKind::VoucherStornoed {
            original: original.id(),
            storno: prepared.posted.id()
        }
    );
}

#[test]
fn test_prepare_post_first_voucher_gets_seq_one() {
    let ledger = Ledger::new();
    let (clk, ids) = (clock(), SequentialIdGen::new());
    let inputs = ledger.inputs(None);
    let dr = draft(1, d(2026, 3, 1), sale_lines());
    let year = resolve_year(&dr, &inputs).unwrap();
    let p = prepare_post(dr, year, 0, &inputs, &meta(&clk, &ids)).unwrap();
    assert_eq!(p.posted.number().seq, 1);
    assert!(p.updated_original.is_none());
    assert_eq!(p.events.len(), 1);
    assert_eq!(
        p.events[0].kind,
        AuditKind::VoucherPosted {
            id: p.posted.id(),
            number: p.posted.number().clone()
        }
    );
}

#[test]
fn test_resolve_year_returns_the_year_containing_the_date() {
    let ledger = Ledger::new();
    let dr = draft(1, d(2026, 6, 1), sale_lines());
    assert_eq!(
        resolve_year(&dr, &ledger.inputs(None)).unwrap(),
        year_2026().id()
    );
}

#[test]
fn test_resolve_year_unbalanced_draft_returns_d5_error_unchanged() {
    let ledger = Ledger::new();
    let lines = vec![
        VoucherLine::debit(acc(1930), kr("100.00")),
        VoucherLine::credit(acc(3001), kr("90.00")),
    ];
    let e = resolve_year(&draft(1, d(2026, 6, 1), lines), &ledger.inputs(None)).unwrap_err();
    let expected = AccountingError::from(VoucherError::Unbalanced {
        debit: kr("100.00"),
        credit: kr("90.00"),
    });
    assert_eq!(e.to_string(), expected.to_string());
    assert!(matches!(e, AccountingError::InvalidInput { .. }));
}

#[test]
fn test_resolve_year_date_in_closed_year_returns_d5_date_not_postable() {
    let ledger = Ledger::new();
    let e = resolve_year(&draft(1, d(2025, 6, 1), sale_lines()), &ledger.inputs(None)).unwrap_err();
    assert!(matches!(e, AccountingError::InvalidInput { .. }), "{e}");
    assert!(e.to_string().contains("closed"), "{e}");
}

#[test]
fn test_resolve_year_storno_of_already_stornoed_returns_d5_already_stornoed() {
    let ledger = Ledger::new();
    let (clk, ids) = (clock(), SequentialIdGen::new());
    let original = post_plain(&ledger, 1, d(2026, 3, 1), 1);
    let first = original.storno(vid(2), d(2026, 3, 2), &clk).unwrap();
    let second = original.storno(vid(3), d(2026, 3, 3), &clk).unwrap();
    let inputs = ledger.inputs(Some(&original));
    let year = resolve_year(&first, &inputs).unwrap();
    let posted = prepare_post(first, year, 1, &inputs, &meta(&clk, &ids))
        .unwrap()
        .posted;
    let marked = original.with_stornoed_by(&posted).unwrap();

    let e = resolve_year(&second, &ledger.inputs(Some(&marked))).unwrap_err();

    assert!(matches!(e, AccountingError::InvalidInput { .. }));
    assert!(e.to_string().contains("already stornoed"), "{e}");
}

#[test]
fn test_prepare_post_seq_overflow_returns_conflict() {
    let ledger = Ledger::new();
    let (clk, ids) = (clock(), SequentialIdGen::new());
    let inputs = ledger.inputs(None);
    let dr = draft(1, d(2026, 3, 1), sale_lines());
    let year = resolve_year(&dr, &inputs).unwrap();
    let e = prepare_post(dr, year, u32::MAX, &inputs, &meta(&clk, &ids))
        .err()
        .expect("overflow");
    assert!(matches!(e, AccountingError::StorageConflict { .. }), "{e}");
}

#[test]
fn test_prepare_post_event_ids_come_from_meta_ids() {
    let ledger = Ledger::new();
    let clk = clock();
    let ids = SequentialIdGen::starting_at(100);
    let original = post_plain(&ledger, 1, d(2026, 3, 1), 1);
    let storno = original.storno(vid(2), d(2026, 3, 2), &clk).unwrap();
    let inputs = ledger.inputs(Some(&original));
    let year = resolve_year(&storno, &inputs).unwrap();
    let p = prepare_post(storno, year, 1, &inputs, &meta(&clk, &ids)).unwrap();
    let got: Vec<Uuid> = p.events.iter().map(|e| e.id.as_uuid()).collect();
    assert_eq!(got, vec![Uuid::from_u128(100), Uuid::from_u128(101)]);

    let plain = draft(5, d(2026, 4, 1), sale_lines());
    let plain_inputs = ledger.inputs(None);
    let year = resolve_year(&plain, &plain_inputs).unwrap();
    let ids = SequentialIdGen::starting_at(100);
    let p = prepare_post(plain, year, 0, &plain_inputs, &meta(&clk, &ids)).unwrap();
    assert_eq!(p.events.len(), 1);
    assert_eq!(p.events[0].id.as_uuid(), Uuid::from_u128(100));
}

fn request(closing_count: usize, expected: usize) -> CloseYearRequest {
    CloseYearRequest {
        year: year_2026().id(),
        closing: (0..closing_count)
            .map(|i| draft(900 + i as u128, d(2026, 12, 31), sale_lines()))
            .collect(),
        expected_posted_count: expected,
    }
}

#[test]
fn test_check_close_with_drafts_in_year_returns_conflict() {
    let ledger = Ledger::new();
    let e = check_close(&request(0, 3), &ledger.years, 2, 3).unwrap_err();
    assert!(matches!(e, AccountingError::StorageConflict { .. }));
    assert!(e.to_string().contains('2'), "{e}");
}

#[test]
fn test_check_close_with_stale_count_returns_conflict() {
    let ledger = Ledger::new();
    let e = check_close(&request(0, 3), &ledger.years, 0, 4).unwrap_err();
    assert!(matches!(e, AccountingError::StorageConflict { .. }));
    assert!(e.to_string().contains("changed since"), "{e}");
}

#[test]
fn test_check_close_on_closed_year_returns_conflict() {
    let ledger = Ledger::new();
    let mut req = request(0, 0);
    req.year = year_2025().id();
    let e = check_close(&req, &ledger.years, 0, 0).unwrap_err();
    assert!(matches!(e, AccountingError::StorageConflict { .. }));
}

#[test]
fn test_check_close_unknown_year_returns_not_found() {
    let ledger = Ledger::new();
    let mut req = request(0, 0);
    req.year = FiscalYearId::from(Uuid::from_u128(77));
    let e = check_close(&req, &ledger.years, 0, 0).unwrap_err();
    assert!(
        matches!(e, AccountingError::NotFound { ref entity, .. } if entity == "fiscal year"),
        "{e}"
    );
}

#[test]
fn test_check_close_with_empty_closing_list_is_ok() {
    let ledger = Ledger::new();
    assert!(check_close(&request(0, 5), &ledger.years, 0, 5).is_ok());
}

#[test]
fn test_ensure_closing_year_other_year_returns_invalid_input() {
    let req = request(0, 0);
    assert!(ensure_closing_year(req.year, &req).is_ok());
    let e = ensure_closing_year(year_2025().id(), &req).unwrap_err();
    assert!(matches!(e, AccountingError::InvalidInput { .. }));
}

#[test]
fn test_year_closed_event_carries_year_actor_and_clock_time() {
    let (clk, ids) = (clock(), SequentialIdGen::starting_at(50));
    let ev = year_closed_event(year_2026().id(), &meta(&clk, &ids));
    assert_eq!(
        ev.kind,
        AuditKind::YearClosed {
            id: year_2026().id()
        }
    );
    assert_eq!(ev.actor, "tester");
    assert_eq!(ev.at, accounting_domain::Clock::now(&clk));
    assert_eq!(ev.id.as_uuid(), Uuid::from_u128(50));
}
