mod common;

use accounting_domain::audit::AuditKind;
use accounting_domain::reports::DateRange;
use accounting_domain::MomsRuta;
use accounting_service::{AccountingOperations, AuditFilter};
use common::*;
use std::sync::Arc;

async fn post(ctx: &impl AccountingOperations, lines: Vec<(u16, i64, bool)>) {
    use accounting_domain::voucher::VoucherLine;
    let mut input = new_draft(d(2026, 3, 10), 1930, 3001, 1);
    input.lines = lines
        .into_iter()
        .map(|(a, ore, debit)| {
            if debit {
                VoucherLine::debit(acct(a), kr(ore))
            } else {
                VoucherLine::credit(acct(a), kr(ore))
            }
        })
        .collect();
    let (draft, _) = ctx.create_draft(input).await.unwrap();
    ctx.post_draft(draft.id).await.unwrap();
}

#[tokio::test]
async fn test_resultatrakning_profit_is_positive() {
    let ctx = fixture().await;
    post(&ctx, vec![(1930, 100_000, true), (3001, 100_000, false)]).await;
    let year = ctx.fiscal_year_containing(d(2026, 3, 10)).await.unwrap();
    let rr = ctx.resultatrakning(year.id()).await.unwrap();

    assert_eq!(rr.arets_resultat, kr(100_000));
}

#[tokio::test]
async fn test_momsdeklaration_input_vat_from_debit_side() {
    let ctx = fixture().await;
    post(
        &ctx,
        vec![
            (6110, 100_000, true),
            (2640, 25_000, true),
            (1930, 125_000, false),
        ],
    )
    .await;
    let period = DateRange::new(d(2026, 3, 1), d(2026, 3, 31)).unwrap();
    let moms = ctx.momsdeklaration(period).await.unwrap();

    assert_eq!(moms.get(MomsRuta::R48), kr(25_000));
}

#[tokio::test]
async fn test_list_audit_events_records_every_mutation_with_actor() {
    let ctx = fixture().await;
    post(&ctx, vec![(1930, 100_000, true), (3001, 100_000, false)]).await;
    let events = ctx.list_audit_events(AuditFilter::default()).await.unwrap();
    let has = |f: fn(&AuditKind) -> bool| events.iter().any(|e| f(&e.kind));

    assert!(has(|k| matches!(k, AuditKind::SettingsChanged)));
    assert!(has(|k| matches!(k, AuditKind::DraftCreated { .. })));
    assert!(has(|k| matches!(k, AuditKind::VoucherPosted { .. })));
    assert!(events.iter().all(|e| e.actor == "test"));
}

#[tokio::test]
async fn test_saldobalans_huvudbok_and_lists_cover_posted_vouchers() {
    let ctx = fixture().await;
    post(&ctx, vec![(1930, 100_000, true), (3001, 100_000, false)]).await;
    let year = ctx.fiscal_year_containing(d(2026, 3, 10)).await.unwrap();
    let range = DateRange::of_year(&year);

    assert_eq!(ctx.grundbok(range).await.unwrap().len(), 1);
    assert_eq!(
        ctx.verifikationslista(year.id(), None).await.unwrap().len(),
        1
    );
    assert!(ctx.huvudbok(acct(1930), range).await.is_ok());
    assert!(ctx.saldobalans(year.id()).await.is_ok());
    assert!(ctx.balansrakning(d(2026, 12, 31)).await.is_ok());
}

#[tokio::test]
async fn test_operations_trait_is_object_safe() {
    let ctx = fixture().await;
    let ops: Arc<dyn AccountingOperations> = Arc::new(ctx);

    assert_eq!(ops.get_settings().await.unwrap().name, "Test AB");
}
