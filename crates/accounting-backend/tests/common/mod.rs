#![allow(dead_code)]
use accounting_backend::{PostingInputs, PostingMeta};
use accounting_domain::chart::Account;
use accounting_domain::period::{FiscalYear, FiscalYearStatus};
use accounting_domain::voucher::{DraftVoucher, PostedVoucher, VoucherLine};
use accounting_domain::{
    AccountNumber, Amount, CompanySettings, FiscalYearId, FixedClock, OrgNumber, SequentialIdGen,
    SeriesCode, VoucherId,
};
use chrono::{NaiveDate, TimeZone, Utc};
use uuid::Uuid;

pub fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("fixture date")
}

pub fn acc(n: u16) -> AccountNumber {
    AccountNumber::new(n).expect("fixture account")
}

pub fn kr(s: &str) -> Amount {
    s.parse().expect("fixture amount")
}

pub fn clock() -> FixedClock {
    FixedClock::new(Utc.with_ymd_and_hms(2026, 10, 12, 9, 0, 0).unwrap())
}

pub fn year_2026() -> FiscalYear {
    FiscalYear::restore(
        FiscalYearId::from(Uuid::from_u128(2026)),
        d(2026, 1, 1),
        d(2026, 12, 31),
        FiscalYearStatus::Open,
    )
}

pub fn year_2025() -> FiscalYear {
    FiscalYear::restore(
        FiscalYearId::from(Uuid::from_u128(2025)),
        d(2025, 1, 1),
        d(2025, 12, 31),
        FiscalYearStatus::Closed,
    )
}

pub fn chart() -> Vec<Account> {
    [
        (1930, "Företagskonto"),
        (2099, "Årets resultat"),
        (3001, "Försäljning"),
        (6110, "Kontorsmaterial"),
    ]
    .iter()
    .map(|(n, name)| Account::new(acc(*n), name).expect("fixture account"))
    .collect()
}

pub fn settings() -> CompanySettings {
    CompanySettings::new(
        "Exempel AB",
        OrgNumber::parse("556677-8899").expect("fixture org"),
        None,
        SeriesCode::default(),
    )
    .expect("fixture settings")
}

pub struct Ledger {
    pub accounts: Vec<Account>,
    pub years: Vec<FiscalYear>,
    pub settings: CompanySettings,
}

impl Ledger {
    pub fn new() -> Self {
        Self {
            accounts: chart(),
            years: vec![year_2025(), year_2026()],
            settings: settings(),
        }
    }

    pub fn inputs<'a>(&'a self, original: Option<&'a PostedVoucher>) -> PostingInputs<'a> {
        PostingInputs {
            accounts: &self.accounts,
            years: &self.years,
            settings: &self.settings,
            storno_original: original,
        }
    }
}

pub fn draft(id: u128, date: NaiveDate, lines: Vec<VoucherLine>) -> DraftVoucher {
    let mut d = DraftVoucher::new(
        VoucherId::from(Uuid::from_u128(id)),
        SeriesCode::default(),
        date,
        "Test",
        &clock(),
    );
    d.lines = lines;
    d
}

pub fn sale_lines() -> Vec<VoucherLine> {
    vec![
        VoucherLine::debit(acc(1930), kr("100.00")),
        VoucherLine::credit(acc(3001), kr("100.00")),
    ]
}

pub fn meta<'a>(clock: &'a FixedClock, ids: &'a SequentialIdGen) -> PostingMeta<'a> {
    PostingMeta {
        posted_by: "tester",
        clock,
        ids,
    }
}
