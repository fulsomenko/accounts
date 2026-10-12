mod common;

use accounting_backend::{prepare_import, ImportItem};
use accounting_core::AccountingError;
use accounting_domain::audit::AuditKind;
use accounting_domain::voucher::VoucherNumber;
use accounting_domain::{SequentialIdGen, SeriesCode};
use chrono::{DateTime, TimeZone, Utc};
use common::*;

fn at(m: u32, day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, m, day, 0, 0, 0).unwrap()
}

fn item(id: u128, year: accounting_domain::FiscalYearId, seq: u32) -> ImportItem {
    ImportItem {
        draft: draft(id, d(2026, 1, 11), sale_lines()),
        number: VoucherNumber {
            series: SeriesCode::default(),
            year,
            seq,
        },
        registered_at: at(1, 11),
        posted_by: "max".into(),
    }
}

#[test]
fn test_prepare_import_keeps_number_and_registered_at() {
    let ledger = Ledger::new();
    let (clk, ids) = (clock(), SequentialIdGen::new());
    let inputs = ledger.inputs(None);

    let p = prepare_import(item(1, year_2026().id(), 1), 0, &inputs, &meta(&clk, &ids)).unwrap();

    assert_eq!(p.posted.number().seq, 1);
    assert_eq!(p.posted.registered_at(), at(1, 11));
    assert_eq!(p.posted.posted_by(), "max");
    assert_eq!(p.events.len(), 1);
    assert_eq!(p.events[0].actor, "tester");
    assert_eq!(
        p.events[0].kind,
        AuditKind::VoucherImported {
            id: p.posted.id(),
            number: p.posted.number().clone()
        }
    );
}

#[test]
fn test_prepare_import_gap_returns_conflict() {
    let ledger = Ledger::new();
    let (clk, ids) = (clock(), SequentialIdGen::new());

    let e = prepare_import(
        item(1, year_2026().id(), 5),
        3,
        &ledger.inputs(None),
        &meta(&clk, &ids),
    )
    .err()
    .unwrap();

    assert!(matches!(e, AccountingError::StorageConflict { .. }), "{e}");
    assert!(e.to_string().contains("continues at 4"), "{e}");
}

#[test]
fn test_prepare_import_year_mismatch_returns_conflict() {
    let ledger = Ledger::new();
    let (clk, ids) = (clock(), SequentialIdGen::new());

    let e = prepare_import(
        item(1, year_2025().id(), 1),
        0,
        &ledger.inputs(None),
        &meta(&clk, &ids),
    )
    .err()
    .unwrap();

    assert!(matches!(e, AccountingError::StorageConflict { .. }), "{e}");
}
