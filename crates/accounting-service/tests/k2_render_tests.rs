mod common;

use accounting_backend_memory::MemoryBackend;
use accounting_domain::k2::{render_markdown, K2Input};
use accounting_domain::{Amount, FixedClock, OrgNumber, SequentialIdGen, VatPeriod};
use accounting_service::{AccountingContext, AccountingOperations, InitCompany};
use chrono::{TimeZone, Utc};
use common::close_year::post_worked_2025;
use common::*;
use std::sync::Arc;

fn input() -> K2Input {
    K2Input {
        allmant_om_verksamheten: "Konsultverksamhet.".into(),
        vasentliga_handelser: "Inga.".into(),
        medelantal_anstallda: 1,
        medelantal_anstallda_foregaende: None,
        utdelning: Amount::ZERO,
        styrelse: vec!["Anna Andersson".into()],
    }
}

async fn exempel_ab() -> (AccountingContext, accounting_domain::FiscalYearId) {
    let at = Utc.with_ymd_and_hms(2026, 3, 1, 10, 15, 0).unwrap();
    let ctx = AccountingContext::new(
        Arc::new(MemoryBackend::new()),
        Arc::new(FixedClock::new(at)),
        Arc::new(SequentialIdGen::new()),
    )
    .with_actor("tester");
    let init = InitCompany {
        name: "Exempel AB".into(),
        org_number: OrgNumber::parse("556000-0100").unwrap(),
        vat_period: Some(VatPeriod::Quarterly),
        default_series: series("A"),
        first_year_start: d(2025, 1, 1),
        first_year_end: d(2025, 12, 31),
    };
    ctx.initialize(init).await.unwrap();
    let year = ctx.list_fiscal_years().await.unwrap()[0].id();
    post_worked_2025(&ctx).await;
    (ctx, year)
}

#[tokio::test]
async fn test_k2_document_for_closed_year_balances() {
    let (ctx, year) = exempel_ab().await;
    ctx.close_year(year, Some(kr(181_300))).await.unwrap();
    let doc = ctx.k2_document(year, input()).await.unwrap();
    let bs = &doc.balansrakning;
    assert_eq!(
        bs.value_of("SUMMA TILLGÅNGAR").unwrap().current,
        kr(3_630_000)
    );
    assert_eq!(
        bs.value_of("SUMMA TILLGÅNGAR"),
        bs.value_of("SUMMA EGET KAPITAL OCH SKULDER")
    );
    let md = render_markdown(&doc);
    assert!(md.contains("# Årsredovisning för Exempel AB"));
    assert!(md.contains("36 300"));
}

#[tokio::test]
async fn test_k2_document_for_open_year_rejected() {
    let (ctx, year) = exempel_ab().await;
    let err = ctx.k2_document(year, input()).await.unwrap_err();
    assert!(err.to_string().contains("closed"), "{err}");
}
