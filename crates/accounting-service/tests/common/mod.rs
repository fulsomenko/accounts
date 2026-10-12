#![allow(dead_code)]

use accounting_backend_memory::MemoryBackend;
use accounting_domain::voucher::VoucherLine;
use accounting_domain::{
    AccountNumber, Amount, FixedClock, OrgNumber, SequentialIdGen, SeriesCode, VatPeriod,
};
use accounting_service::{
    AccountingContext, AccountingOperations, InitCompany, NewDraft, SettingsUpdate,
};
use chrono::{NaiveDate, TimeZone, Utc};
use std::sync::Arc;

pub fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("date")
}

pub fn acct(n: u16) -> AccountNumber {
    AccountNumber::new(n).expect("account number")
}

pub fn series(code: &str) -> SeriesCode {
    SeriesCode::new(code).expect("series")
}

pub fn kr(ore: i64) -> Amount {
    Amount::from_ore(ore)
}

pub fn context_at(backend: Arc<MemoryBackend>, y: i32, m: u32, day: u32) -> AccountingContext {
    let at = Utc.with_ymd_and_hms(y, m, day, 10, 0, 0).unwrap();
    AccountingContext::new(
        backend,
        Arc::new(FixedClock::new(at)),
        Arc::new(SequentialIdGen::new()),
    )
    .with_actor("test")
}

pub fn bare_context() -> AccountingContext {
    context_at(Arc::new(MemoryBackend::new()), 2026, 3, 15)
}

pub fn init_input(year_end: NaiveDate) -> InitCompany {
    InitCompany {
        name: "Test AB".into(),
        org_number: OrgNumber::parse("556677-8899").expect("org"),
        vat_period: Some(VatPeriod::Quarterly),
        default_series: series("A"),
        first_year_start: d(2026, 1, 1),
        first_year_end: year_end,
    }
}

pub async fn fixture() -> AccountingContext {
    let ctx = bare_context();
    ctx.initialize(init_input(d(2026, 12, 31)))
        .await
        .expect("initialize");
    ctx
}

pub fn new_draft(date: NaiveDate, debit: u16, credit: u16, ore: i64) -> NewDraft {
    NewDraft {
        series: None,
        date,
        description: "Test".into(),
        lines: vec![
            VoucherLine::debit(acct(debit), kr(ore)),
            VoucherLine::credit(acct(credit), kr(ore)),
        ],
        underlag: Vec::new(),
    }
}

pub fn rename(name: &str) -> SettingsUpdate {
    SettingsUpdate {
        name: Some(name.into()),
        ..SettingsUpdate::default()
    }
}

pub mod worked_example;

pub mod close_year;
