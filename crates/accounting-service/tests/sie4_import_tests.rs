mod common;

use accounting_backend_memory::MemoryBackend;
use accounting_domain::audit::AuditKind;
use accounting_domain::sie4::{from_cp437, to_cp437};
use accounting_service::{AccountingContext, AccountingOperations, AuditFilter, PostedFilter};
use chrono::{TimeZone, Utc};
use common::worked_example::{context, post_worked_example, seed_six_account_company};
use common::*;
use std::sync::Arc;

const FIXTURE: &[u8] = include_bytes!("../../accounting-domain/tests/fixtures/minimal.se");

fn importer() -> (AccountingContext, Arc<MemoryBackend>) {
    let at = Utc.with_ymd_and_hms(2026, 10, 12, 12, 0, 0).unwrap();
    let backend = Arc::new(MemoryBackend::new());
    (context(backend.clone(), at).with_actor("importer"), backend)
}

async fn export_2026(ctx: &AccountingContext) -> Vec<u8> {
    let year = ctx.list_fiscal_years().await.unwrap()[0].id();
    ctx.export_sie4(year).await.unwrap()
}

fn with_program_of(text: &str, exported: &str) -> String {
    let program = exported
        .lines()
        .find(|l| l.starts_with("#PROGRAM"))
        .unwrap();
    text.lines()
        .map(|l| {
            if l.starts_with("#PROGRAM") {
                program
            } else {
                l
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

#[tokio::test]
async fn test_sie4_roundtrip_fixture_import_export_byte_equal() {
    let (ctx, _) = importer();
    seed_six_account_company(&ctx).await;

    ctx.import_sie4(FIXTURE).await.unwrap();

    let exported = from_cp437(&export_2026(&ctx).await);
    assert_eq!(exported, with_program_of(&from_cp437(FIXTURE), &exported));
}

#[tokio::test]
async fn test_sie4_roundtrip_export_import_export_byte_equal() {
    let at = Utc.with_ymd_and_hms(2026, 10, 12, 12, 0, 0).unwrap();
    let first = context(Arc::new(MemoryBackend::new()), at);
    seed_six_account_company(&first).await;
    post_worked_example(&first).await;
    let bytes1 = export_2026(&first).await;
    let (second, _) = importer();
    seed_six_account_company(&second).await;

    second.import_sie4(&bytes1).await.unwrap();

    assert_eq!(bytes1, export_2026(&second).await);
}

#[tokio::test]
async fn test_import_sie4_preserves_regdatum_sign_and_number() {
    let (ctx, _) = importer();
    seed_six_account_company(&ctx).await;

    let (summary, _) = ctx.import_sie4(FIXTURE).await.unwrap();

    assert_eq!(summary.posted_imported, ["A1", "A2", "A3", "A4"]);
    let posted = ctx.list_posted(PostedFilter::default()).await.unwrap();
    let a3 = posted.iter().find(|v| v.number().seq == 3).unwrap();
    assert_eq!(a3.registered_at().date_naive(), d(2026, 3, 16));
    assert_eq!(a3.posted_by(), "max");
    assert_eq!(a3.description(), "Konsultarvode \"Faktura 1\"");
    let imported = ctx
        .list_audit_events(AuditFilter::default())
        .await
        .unwrap()
        .into_iter()
        .filter(|e| matches!(e.kind, AuditKind::VoucherImported { .. }))
        .count();
    assert_eq!(imported, 4);
}

#[tokio::test]
async fn test_import_sie4_then_post_continues_sequence() {
    let (ctx, _) = importer();
    seed_six_account_company(&ctx).await;
    ctx.import_sie4(FIXTURE).await.unwrap();

    let (draft, _) = ctx
        .create_draft(new_draft(d(2026, 5, 2), 1930, 3001, 100))
        .await
        .unwrap();
    let (posted, _) = ctx.post_draft(draft.id).await.unwrap();

    assert_eq!(posted.number().to_string(), "A5");
}

#[tokio::test]
async fn test_import_sie4_failed_plan_writes_nothing() {
    let (ctx, _) = importer();
    seed_six_account_company(&ctx).await;
    let text = from_cp437(FIXTURE);
    let gap = text
        .replace("#VER A 2 ", "#VER A 3 ")
        .replace("#VER A 3 20260315", "#VER A 4 20260315");
    let file = gap.replace(
        "#KONTO 6570",
        "#KONTO 6540 \"IT-tj\u{e4}nster\"\n#KONTO 6570",
    );
    let audit_before = ctx.list_audit_events(AuditFilter::default()).await.unwrap();

    let result = ctx.import_sie4(&to_cp437(&file)).await;

    assert!(result.is_err());
    assert!(ctx.get_account(acct(6540)).await.is_err());
    assert!(ctx
        .list_posted(PostedFilter::default())
        .await
        .unwrap()
        .is_empty());
    assert!(ctx.list_drafts().await.unwrap().is_empty());
    let audit_after = ctx.list_audit_events(AuditFilter::default()).await.unwrap();
    assert_eq!(audit_after.len(), audit_before.len());
}
