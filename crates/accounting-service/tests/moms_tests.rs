mod common;

use accounting_backend_memory::MemoryBackend;
use accounting_core::AccountingError;
use accounting_domain::reports::DateRange;
use accounting_domain::MomsRuta;
use accounting_service::{
    moms_report, AccountingContext, AccountingOperations, Invalidation, MomsReport, PostedFilter,
};
use chrono::{TimeZone, Utc};
use common::worked_example::{
    context, post_worked_example, seed_moms_purchase, seed_six_account_company,
};
use common::{acct, d, kr};
use std::sync::Arc;

async fn seeded() -> AccountingContext {
    let at = Utc.with_ymd_and_hms(2026, 10, 12, 12, 0, 0).unwrap();
    let ctx = context(Arc::new(MemoryBackend::new()), at);
    seed_six_account_company(&ctx).await;
    post_worked_example(&ctx).await;
    seed_moms_purchase(&ctx).await;
    ctx
}

fn q1() -> DateRange {
    DateRange::new(d(2026, 1, 1), d(2026, 3, 31)).unwrap()
}

fn amount_of(report: &MomsReport, code: &str) -> accounting_domain::Amount {
    report.boxes.iter().find(|b| b.code == code).unwrap().amount
}

#[tokio::test]
async fn test_moms_report_box_49_equals_26xx_reconciliation_on_worked_example() {
    let ctx = seeded().await;
    assert_eq!(
        ctx.get_account(acct(2610)).await.unwrap().vat_box,
        Some(MomsRuta::R10)
    );
    assert_eq!(
        ctx.get_account(acct(2640)).await.unwrap().vat_box,
        Some(MomsRuta::R48)
    );

    let report = moms_report(&ctx, "2026-Q1").await.unwrap();

    assert_eq!(report.boxes.len(), 29);
    assert_eq!(amount_of(&report, "05"), kr(1_000_000));
    assert_eq!(amount_of(&report, "10"), kr(250_000));
    assert_eq!(amount_of(&report, "48"), kr(20_000));
    assert_eq!(amount_of(&report, "49"), kr(230_000));
    let others = report
        .boxes
        .iter()
        .filter(|b| !["05", "10", "48", "49"].contains(&b.code.as_str()));
    assert!(others.into_iter().all(|b| b.amount.is_zero()));
    assert_eq!(report.reconciliation.vat_range_net, kr(230_000));
    assert!(report.reconciliation.difference.is_zero());
    assert!(report.reconciliation.reconciled);
    assert_eq!((report.start, report.end), (d(2026, 1, 1), d(2026, 3, 31)));
    assert_eq!(report.org_number, "556677-8899");
}

#[tokio::test]
async fn test_moms_report_excludes_vouchers_outside_period() {
    let ctx = seeded().await;
    let report = moms_report(&ctx, "2026-Q2").await.unwrap();
    for code in ["05", "10", "48"] {
        assert!(amount_of(&report, code).is_zero(), "box {code}");
    }
    assert!(report.reconciliation.reconciled);
}

#[tokio::test]
async fn test_moms_report_unchanged_after_settlement_posted() {
    let ctx = seeded().await;
    let before = moms_report(&ctx, "2026-Q1").await.unwrap();
    let (draft, _) = ctx.settle_moms(q1()).await.unwrap();
    ctx.post_draft(draft.id).await.unwrap();
    let after = moms_report(&ctx, "2026-Q1").await.unwrap();
    assert_eq!(before, after);
}

#[tokio::test]
async fn test_settle_moms_creates_unposted_draft_moving_26xx_to_2650() {
    let ctx = seeded().await;
    let (draft, invalidation) = ctx.settle_moms(q1()).await.unwrap();

    assert_eq!(draft.date, d(2026, 3, 31));
    assert_eq!(draft.series.as_str(), "A");
    assert_eq!(draft.description, "Momsredovisning 2026-01-01..2026-03-31");
    let mut lines: Vec<_> = draft
        .lines
        .iter()
        .map(|l| (l.account.get(), l.debit, l.credit))
        .collect();
    lines.sort_by_key(|l| l.0);
    let zero = kr(0);
    assert_eq!(
        lines,
        vec![
            (2610, kr(250_000), zero),
            (2640, zero, kr(20_000)),
            (2650, zero, kr(230_000)),
        ]
    );
    assert_eq!(invalidation, Invalidation::drafts());
    let posted = ctx.list_posted(PostedFilter::default()).await.unwrap();
    assert_eq!(posted.len(), 5);
    let drafts = ctx.list_drafts().await.unwrap();
    assert!(drafts.iter().any(|x| x.id == draft.id));
}

#[tokio::test]
async fn test_settle_moms_empty_period_is_invalid_input() {
    let ctx = seeded().await;
    let q3 = DateRange::new(d(2026, 7, 1), d(2026, 9, 30)).unwrap();
    match ctx.settle_moms(q3).await {
        Err(AccountingError::InvalidInput { message }) => {
            assert!(message.contains("nothing to settle"), "{message}")
        }
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}
