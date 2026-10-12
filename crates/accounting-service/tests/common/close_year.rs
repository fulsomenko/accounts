use super::{acct, context_at, d, init_input, kr, series};
use accounting_backend_memory::MemoryBackend;
use accounting_domain::period::FiscalYear;
use accounting_domain::voucher::{PostedVoucher, VoucherLine};
use accounting_service::{AccountingContext, AccountingOperations, InitCompany, NewDraft};
use std::sync::Arc;

fn init_2025() -> InitCompany {
    InitCompany {
        first_year_start: d(2025, 1, 1),
        first_year_end: d(2025, 12, 31),
        ..init_input(d(2025, 12, 31))
    }
}

pub async fn two_years() -> (AccountingContext, FiscalYear, FiscalYear) {
    let ctx = context_at(Arc::new(MemoryBackend::new()), 2026, 3, 15).with_actor("tester");
    ctx.initialize(init_2025()).await.unwrap();
    ctx.create_fiscal_year(d(2026, 1, 1), d(2026, 12, 31))
        .await
        .unwrap();
    let years = ctx.list_fiscal_years().await.unwrap();
    (ctx, years[0].clone(), years[1].clone())
}

pub async fn post(
    ctx: &AccountingContext,
    series_code: &str,
    date: chrono::NaiveDate,
    lines: Vec<VoucherLine>,
) -> PostedVoucher {
    let input = NewDraft {
        series: Some(series(series_code)),
        date,
        description: "Test".into(),
        lines,
        underlag: Vec::new(),
    };
    let (draft, _) = ctx.create_draft(input).await.unwrap();
    ctx.post_draft(draft.id).await.unwrap().0
}

pub fn dr(n: u16, ore: i64) -> VoucherLine {
    VoucherLine::debit(acct(n), kr(ore))
}

pub fn cr(n: u16, ore: i64) -> VoucherLine {
    VoucherLine::credit(acct(n), kr(ore))
}

pub async fn post_worked_2025(ctx: &AccountingContext) {
    let date = d(2025, 3, 1);
    post(
        ctx,
        "IB",
        d(2025, 1, 1),
        vec![dr(1930, 2_500_000), cr(2081, 2_500_000)],
    )
    .await;
    post(
        ctx,
        "A",
        date,
        vec![dr(1930, 1_250_000), cr(3001, 1_000_000), cr(2611, 250_000)],
    )
    .await;
    post(
        ctx,
        "A",
        d(2025, 4, 1),
        vec![dr(6570, 120_000), cr(1930, 120_000)],
    )
    .await;
}
