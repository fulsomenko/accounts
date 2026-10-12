mod common;

use accounting_backend_memory::MemoryBackend;
use accounting_domain::sru::{Ink2sAdjustments, Ink2sAnswers};
use accounting_domain::{FixedClock, OrgNumber, SequentialIdGen, VatPeriod};
use accounting_service::{AccountingContext, AccountingOperations, InitCompany, Ink2Request};
use chrono::{DateTime, TimeZone, Utc};
use common::close_year::{post_worked_2025, two_years};
use common::*;
use std::sync::Arc;

const BLANKETTER: &str = include_str!("fixtures/ink2_blanketter.sru");

fn at() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 3, 1, 10, 15, 0).unwrap()
}

fn request() -> Ink2Request {
    Ink2Request {
        sender_postnr: "12345".into(),
        sender_postort: "SKATTSTAD".into(),
        sender_adress: None,
        answers: Ink2sAnswers {
            uppdragstagare_bitratt: false,
            reviderad: false,
        },
        adjustments: Ink2sAdjustments::default(),
    }
}

async fn exempel_ab() -> (AccountingContext, accounting_domain::FiscalYearId) {
    let ctx = AccountingContext::new(
        Arc::new(MemoryBackend::new()),
        Arc::new(FixedClock::new(at())),
        Arc::new(SequentialIdGen::new()),
    )
    .with_actor("tester");
    let input = InitCompany {
        name: "Exempel AB".into(),
        org_number: OrgNumber::parse("556000-0100").unwrap(),
        vat_period: Some(VatPeriod::Quarterly),
        default_series: series("A"),
        first_year_start: d(2025, 1, 1),
        first_year_end: d(2025, 12, 31),
    };
    ctx.initialize(input).await.unwrap();
    let year = ctx.list_fiscal_years().await.unwrap()[0].id();
    post_worked_2025(&ctx).await;
    (ctx, year)
}

fn local_stamp(ctx: &AccountingContext) -> String {
    let local = ctx.clock().now().with_timezone(&chrono::Local);
    local.format("%Y%m%d %H%M%S").to_string()
}

fn crlf(text: &str) -> Vec<u8> {
    text.replace('\n', "\r\n").into_bytes()
}

#[tokio::test]
async fn test_export_ink2_for_closed_year_matches_golden() {
    let (ctx, year) = exempel_ab().await;
    ctx.close_year(year, Some(kr(181_300))).await.unwrap();

    let files = ctx.export_ink2(year, request()).await.unwrap();

    let stamp = local_stamp(&ctx);
    let expected = BLANKETTER.replace("{STAMP}", &stamp);
    assert_eq!(files.blanketter, crlf(&expected));
    let info = String::from_utf8(files.info).unwrap();
    assert!(info.contains(&format!("#SKAPAD {stamp}\r\n")));
    assert!(info.contains("#ORGNR 165560000100\r\n#NAMN Exempel AB\r\n#POSTNR 12345\r\n"));
    let program = format!("#PROGRAM accounting {}\r\n", env!("CARGO_PKG_VERSION"));
    assert!(info.contains(&program));
}

#[tokio::test]
async fn test_export_ink2_for_open_year_rejected() {
    let (ctx, year) = exempel_ab().await;

    let err = ctx.export_ink2(year, request()).await.unwrap_err();

    assert!(err.to_string().contains("bokslut close"), "{err}");
}

#[tokio::test]
async fn test_export_ink2_unknown_year_returns_error() {
    let (ctx, _, _) = two_years().await;
    let unknown = accounting_domain::FiscalYearId::from(uuid::Uuid::from_u128(99));

    assert!(ctx.export_ink2(unknown, request()).await.is_err());
}

#[tokio::test]
async fn test_export_ink2_without_tax_writes_result_as_overskott() {
    let (ctx, year) = exempel_ab().await;
    ctx.close_year(year, None).await.unwrap();

    let files = ctx.export_ink2(year, request()).await.unwrap();

    let text = String::from_utf8(files.blanketter).unwrap();
    assert!(text.contains("#UPPGIFT 7104 8800\r\n"), "{text}");
    assert!(!text.contains("#UPPGIFT 7528"));
}
