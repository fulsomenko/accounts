use accounting_backend::{AccountingBackend, PostingMeta};
use accounting_core::AccountingResult;
use accounting_domain::audit::AuditKind;
use accounting_domain::chart::Account;
use accounting_domain::period::{FiscalYear, FiscalYearStatus};
use accounting_domain::voucher::{DraftVoucher, PostedVoucher, VoucherLine};
use accounting_domain::{
    AccountNumber, Amount, AuditEvent, CompanySettings, FiscalYearId, FixedClock, IdGen, OrgNumber,
    SequentialIdGen, SeriesCode, VatPeriod, VoucherId,
};
use chrono::{NaiveDate, TimeZone, Utc};
use std::sync::Arc;
use uuid::Uuid;

pub const ACTOR: &str = "contract";
const SEED_ACCOUNTS: [u16; 9] = [1930, 2099, 2440, 2510, 2650, 3001, 6110, 8910, 8999];

pub fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("fixture date")
}

pub fn series(code: &str) -> SeriesCode {
    SeriesCode::new(code).expect("fixture series")
}

pub fn acct(n: u16) -> AccountNumber {
    AccountNumber::new(n).expect("fixture account number")
}

pub fn clock() -> FixedClock {
    FixedClock::new(Utc.with_ymd_and_hms(2026, 6, 30, 12, 0, 0).unwrap())
}

pub fn ids() -> Arc<SequentialIdGen> {
    Arc::new(SequentialIdGen::new())
}

pub fn event(ids: &dyn IdGen, kind: AuditKind) -> AuditEvent {
    AuditEvent::new(ids, &clock(), ACTOR, kind)
}

fn year(n: u128, y: i32, status: FiscalYearStatus) -> FiscalYear {
    let id = FiscalYearId::from(Uuid::from_u128(n));
    FiscalYear::restore(id, d(y, 1, 1), d(y, 12, 31), status)
}

pub fn year_2025() -> FiscalYear {
    year(2025, 2025, FiscalYearStatus::Open)
}

pub fn year_2026() -> FiscalYear {
    year(2026, 2026, FiscalYearStatus::Open)
}

pub fn year_of(n: i32) -> FiscalYear {
    year(n as u128, n, FiscalYearStatus::Open)
}

pub fn settings() -> CompanySettings {
    CompanySettings::new(
        "Contract AB",
        OrgNumber::parse("559900-0006").expect("fixture org number"),
        Some(VatPeriod::Quarterly),
        series("A"),
    )
    .expect("fixture settings")
}

pub fn account(n: u16, name: &str) -> Account {
    Account::new(acct(n), name).expect("fixture account")
}

/// Debit `debit_acct`, credit `credit_acct`, `ore` each side, series given, fresh id.
pub fn draft(
    ids: &dyn IdGen,
    series_code: &str,
    date: NaiveDate,
    debit_acct: u16,
    credit_acct: u16,
    ore: i64,
) -> DraftVoucher {
    let id = VoucherId::generate(ids);
    let mut draft = DraftVoucher::new(id, series(series_code), date, "Contract voucher", &clock());
    draft
        .lines
        .push(VoucherLine::debit(acct(debit_acct), Amount::from_ore(ore)));
    draft.lines.push(VoucherLine::credit(
        acct(credit_acct),
        Amount::from_ore(ore),
    ));
    draft
}

pub fn storno(ids: &dyn IdGen, original: &PostedVoucher, date: NaiveDate) -> DraftVoucher {
    original
        .storno(VoucherId::generate(ids), date, &clock())
        .expect("fixture storno")
}

pub async fn seed(backend: &dyn AccountingBackend, ids: &dyn IdGen) {
    let ev = |kind| event(ids, kind);
    backend
        .put_settings(settings(), ev(AuditKind::SettingsChanged))
        .await
        .expect("seed settings");
    let chart = SEED_ACCOUNTS.iter().map(|n| account(*n, "Seed")).collect();
    let count = SEED_ACCOUNTS.len();
    backend
        .seed_chart(chart, ev(AuditKind::ChartSeeded { count }))
        .await
        .expect("seed chart");
    for y in [year_2025(), year_2026()] {
        let kind = AuditKind::FiscalYearCreated { id: y.id() };
        backend
            .create_fiscal_year(y, ev(kind))
            .await
            .expect("seed year");
    }
}

pub async fn post(
    backend: &dyn AccountingBackend,
    ids: &dyn IdGen,
    draft: DraftVoucher,
) -> AccountingResult<PostedVoucher> {
    let clock = clock();
    let meta = PostingMeta {
        posted_by: ACTOR,
        clock: &clock,
        ids,
    };
    backend.post_voucher(draft, meta).await
}

pub async fn audit_len(backend: &dyn AccountingBackend) -> usize {
    audit_all(backend).await.len()
}

pub async fn audit_all(backend: &dyn AccountingBackend) -> Vec<AuditEvent> {
    backend
        .list_audit(&Default::default())
        .await
        .expect("list_audit")
}
