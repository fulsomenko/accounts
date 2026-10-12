use super::golden_tests::{d, worked_example, WorkedExample, FIXTURE};
use super::test_docs::doc;
use super::{parse_sie4, plan_import, ImportContext, ImportPlan, Sie4Account, Sie4Document};
use crate::{FixedClock, SequentialIdGen, SruCode};
use accounting_core::{AccountingError, AccountingResult};
use chrono::{TimeZone, Utc};

pub(super) fn fixture_doc() -> Sie4Document {
    parse_sie4(FIXTURE).expect("fixture parses")
}

pub(super) fn plan(doc: &Sie4Document, ex: &WorkedExample) -> AccountingResult<ImportPlan> {
    let ctx = ImportContext {
        settings: &ex.settings,
        chart: &ex.chart,
        years: &ex.years,
        posted: &ex.posted,
    };
    let clock = FixedClock::new(Utc.with_ymd_and_hms(2026, 10, 12, 9, 0, 0).unwrap());
    plan_import(doc, &ctx, &SequentialIdGen::new(), &clock)
}

pub(super) fn empty_store() -> WorkedExample {
    let mut ex = worked_example();
    ex.posted.clear();
    ex
}

fn invalid_message(result: AccountingResult<ImportPlan>) -> String {
    match result {
        Err(AccountingError::InvalidInput { message }) => message,
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

#[test]
fn test_plan_import_keeps_series_and_number() {
    let plan = plan(&fixture_doc(), &empty_store()).expect("plans");
    let year = worked_example().years[0].id();
    let numbers: Vec<(String, u32)> = plan
        .posted
        .iter()
        .map(|v| (v.number.series.to_string(), v.number.seq))
        .collect();
    let expected: Vec<(String, u32)> = (1..=4).map(|n| ("A".to_string(), n)).collect();
    assert_eq!(numbers, expected);
    assert!(plan.posted.iter().all(|v| v.number.year == year));
    assert_eq!(plan.posted[0].registered_on, Some(d(2026, 1, 11)));
    assert_eq!(plan.posted[0].sign.as_deref(), Some("max"));
    assert_eq!(plan.posted[0].draft.date, d(2026, 1, 10));
    assert!(plan.drafts.is_empty());
    assert!(plan.new_accounts.is_empty());
}

#[test]
fn test_plan_import_keeps_file_numbers_when_out_of_order() {
    let records = [
        "#VER L 2 20260105 \"b\"",
        "{",
        "#TRANS 1930 {} 10.00",
        "#TRANS 2081 {} -10.00",
        "}",
        "#VER L 1 20260104 \"a\"",
        "{",
        "#TRANS 1930 {} 5.00",
        "#TRANS 2081 {} -5.00",
        "}",
    ];
    let parsed = parse_sie4(&doc(&records)).expect("parses");
    let plan = plan(&parsed, &empty_store()).expect("plans");
    let by_text = |text: &str| {
        let v = plan.posted.iter().find(|v| v.draft.description == text);
        v.map(|v| v.number.seq)
    };
    assert_eq!(by_text("b"), Some(2));
    assert_eq!(by_text("a"), Some(1));
    assert_eq!(plan.posted[0].number.seq, 1);
}

#[test]
fn test_plan_import_rejects_other_org_number() {
    let mut doc = fixture_doc();
    doc.org_number = Some("111111-1111".into());
    let message = invalid_message(plan(&doc, &empty_store()));
    assert!(message.contains("111111-1111"), "{message}");
}

#[test]
fn test_plan_import_warns_when_org_number_is_missing() {
    let mut doc = fixture_doc();
    doc.org_number = None;
    let plan = plan(&doc, &empty_store()).expect("plans");
    assert!(plan.warnings.iter().any(|w| w.contains("#ORGNR")));
}

#[test]
fn test_plan_import_rejects_missing_fiscal_year() {
    let mut ex = empty_store();
    ex.years.clear();
    let message = invalid_message(plan(&fixture_doc(), &ex));
    assert!(message.contains("fiscal-year create"), "{message}");
}

#[test]
fn test_plan_import_rejects_gap_after_existing() {
    let ex = worked_example();
    let message = invalid_message(plan(&fixture_doc(), &ex));
    assert!(
        message.contains("series A in 2026 continues at 5 but the file starts at 1"),
        "{message}"
    );
}

#[test]
fn test_plan_import_rejects_gap_inside_file() {
    let mut doc = fixture_doc();
    doc.vouchers[2].number = Some(5);
    let message = invalid_message(plan(&doc, &empty_store()));
    assert!(message.contains("gap"), "{message}");
}

#[test]
fn test_plan_import_rejects_duplicate_numbers_in_file() {
    let mut doc = fixture_doc();
    doc.vouchers[1].number = Some(1);
    let message = invalid_message(plan(&doc, &empty_store()));
    assert!(message.contains("duplicate"), "{message}");
}

#[test]
fn test_plan_import_unnumbered_vouchers_become_drafts() {
    let mut doc = fixture_doc();
    doc.vouchers.truncate(1);
    doc.vouchers[0].series = String::new();
    doc.vouchers[0].number = None;
    let plan = plan(&doc, &empty_store()).expect("plans");
    assert!(plan.posted.is_empty());
    assert_eq!(plan.drafts.len(), 1);
    assert_eq!(plan.drafts[0].series.as_str(), "A");
}

#[test]
fn test_plan_import_creates_missing_accounts_and_warns_on_name_mismatch() {
    let mut doc = fixture_doc();
    doc.accounts.push(Sie4Account {
        number: 6540,
        name: "IT".into(),
        sru_codes: vec!["7500".into()],
    });
    doc.accounts[1].name = "Bank".into();
    let plan = plan(&doc, &empty_store()).expect("plans");
    assert_eq!(plan.new_accounts.len(), 1);
    let account = &plan.new_accounts[0];
    assert_eq!(u16::from(account.number), 6540);
    assert_eq!(account.name, "IT");
    assert_eq!(account.sru_code, Some(SruCode::new(7500).unwrap()));
    assert!(account.active);
    let mismatches = plan.warnings.iter().filter(|w| w.contains("1930")).count();
    assert_eq!(mismatches, 1);
}

#[test]
fn test_plan_import_rejects_account_outside_bas_range() {
    let mut doc = fixture_doc();
    doc.accounts.push(Sie4Account {
        number: 9999,
        name: "x".into(),
        sru_codes: vec![],
    });
    let message = invalid_message(plan(&doc, &empty_store()));
    assert!(message.contains("9999"), "{message}");
}

#[test]
fn test_plan_import_rejects_transdat_different_from_verdatum() {
    let mut doc = fixture_doc();
    doc.vouchers[0].transactions[0].date = Some(d(2026, 1, 11));
    let message = invalid_message(plan(&doc, &empty_store()));
    assert!(message.starts_with("A1:"), "{message}");
    assert!(message.contains("transaction date"), "{message}");
}

#[test]
fn test_plan_import_accepts_transdat_equal_to_verdatum() {
    let mut doc = fixture_doc();
    doc.vouchers[0].transactions[0].date = Some(d(2026, 1, 10));
    assert!(plan(&doc, &empty_store()).is_ok());
}

#[test]
fn test_plan_import_rejects_locked_period_date() {
    let mut ex = empty_store();
    ex.settings.lock_through(d(2026, 1, 31)).expect("lock");
    let message = invalid_message(plan(&fixture_doc(), &ex));
    assert!(message.starts_with("A1:"), "{message}");
    assert!(message.contains("period lock"), "{message}");
}

#[test]
fn test_plan_import_warns_once_about_missing_vat_codes() {
    let plan = plan(&fixture_doc(), &empty_store()).expect("plans");
    let vat = plan.warnings.iter().filter(|w| w.contains("VAT code"));
    assert_eq!(vat.count(), 1);
}

#[test]
fn test_plan_import_drops_zero_lines_with_a_warning() {
    let mut doc = fixture_doc();
    let zero = doc.vouchers[0].transactions[0].clone();
    doc.vouchers[0]
        .transactions
        .push(crate::sie4::Sie4Transaction {
            amount: crate::Amount::ZERO,
            ..zero
        });
    let plan = plan(&doc, &empty_store()).expect("plans");
    assert_eq!(plan.posted[0].draft.lines.len(), 2);
    assert!(plan
        .warnings
        .iter()
        .any(|w| w.contains("A1") && w.contains("zero")));
}

#[test]
fn test_plan_import_warns_once_about_ignored_dimensions() {
    let mut doc = fixture_doc();
    for v in &mut doc.vouchers {
        v.transactions[0].has_objects = true;
    }
    let plan = plan(&doc, &empty_store()).expect("plans");
    let dims = plan.warnings.iter().filter(|w| w.contains("dimensions"));
    assert_eq!(dims.count(), 1);
}
