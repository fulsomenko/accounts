mod common;

use accounting_backend_memory::MemoryBackend;
use accounting_domain::sie4::from_cp437;
use accounting_domain::FiscalYearId;
use accounting_service::{AccountingContext, AccountingOperations};
use chrono::{TimeZone, Utc};
use common::worked_example::{context, post_worked_example, seed_six_account_company};
use std::sync::Arc;

const FIXTURE: &[u8] = include_bytes!("../../accounting-domain/tests/fixtures/minimal.se");

async fn seeded() -> (AccountingContext, FiscalYearId) {
    let at = Utc.with_ymd_and_hms(2026, 10, 12, 12, 0, 0).unwrap();
    let ctx = context(Arc::new(MemoryBackend::new()), at);
    seed_six_account_company(&ctx).await;
    post_worked_example(&ctx).await;
    let year = ctx.list_fiscal_years().await.unwrap()[0].id();
    (ctx, year)
}

fn line_starting<'a>(text: &'a str, prefix: &str) -> &'a str {
    text.lines().find(|l| l.starts_with(prefix)).unwrap()
}

fn normalised_expected(actual: &str) -> String {
    let fixture = from_cp437(FIXTURE);
    let program = line_starting(actual, "#PROGRAM");
    fixture
        .lines()
        .map(|l| {
            if l.starts_with("#PROGRAM") {
                program.to_string()
            } else if l.starts_with("#VER ") {
                let mut parts = l.rsplitn(3, ' ');
                let (sign, _, head) = (parts.next(), parts.next(), parts.next());
                format!("{} 20261012 {}", head.unwrap(), sign.unwrap())
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

#[tokio::test]
async fn test_export_sie4_output_is_cp437_not_utf8() {
    let (ctx, year) = seeded().await;
    let bytes = ctx.export_sie4(year).await.unwrap();

    assert!(bytes.contains(&0x94));
    assert!(!bytes.windows(2).any(|w| w == [0xC3, 0xB6]));
}

#[tokio::test]
async fn test_export_sie4_matches_golden_after_normalising_program_and_regdatum() {
    let (ctx, year) = seeded().await;
    let actual = from_cp437(&ctx.export_sie4(year).await.unwrap());

    assert_eq!(actual, normalised_expected(&actual));
}

#[tokio::test]
async fn test_export_sie4_unknown_year_returns_error() {
    let (ctx, _) = seeded().await;
    let unknown = FiscalYearId::from(uuid::Uuid::from_u128(99));

    assert!(ctx.export_sie4(unknown).await.is_err());
}
