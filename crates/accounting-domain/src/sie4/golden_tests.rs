use super::{build_sie4, from_cp437, write_sie4, GenInfo, Sie4Document};
use crate::chart::Account;
use crate::period::{FiscalYear, FiscalYearStatus};
use crate::settings::CompanySettings;
use crate::voucher::{DraftVoucher, PostedVoucher, PostingCheck, VoucherLine, VoucherNumber};
use crate::{
    AccountNumber, Amount, FiscalYearId, FixedClock, OrgNumber, SeriesCode, SruCode, VatCode,
    VatPeriod, VoucherId,
};
use chrono::{NaiveDate, TimeZone, Utc};
use uuid::Uuid;

pub(super) struct WorkedExample {
    pub settings: CompanySettings,
    pub chart: Vec<Account>,
    pub years: Vec<FiscalYear>,
    pub posted: Vec<PostedVoucher>,
}

pub(super) fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("date")
}

pub(super) fn acc(n: u16) -> AccountNumber {
    AccountNumber::new(n).expect("account")
}

pub(super) fn kr(s: &str) -> Amount {
    s.parse().expect("amount")
}

pub(super) fn year(n: u128, start: NaiveDate, end: NaiveDate) -> FiscalYear {
    let id = FiscalYearId::from(Uuid::from_u128(n));
    FiscalYear::restore(id, start, end, FiscalYearStatus::Open)
}

pub(super) fn settings() -> CompanySettings {
    CompanySettings::new(
        "Exempel AB",
        "5566778899".parse::<OrgNumber>().expect("org"),
        Some(VatPeriod::Quarterly),
        SeriesCode::default(),
    )
    .expect("settings")
}

pub(super) fn gen_info() -> GenInfo {
    GenInfo {
        program_name: "accounting".into(),
        program_version: "0.1.0".into(),
        generated_on: d(2026, 10, 12),
        generated_by: None,
    }
}

fn chart() -> Vec<Account> {
    let rows: [(u16, &str, u16); 6] = [
        (1510, "Kundfordringar", 7251),
        (1930, "Företagskonto", 7281),
        (2081, "Aktiekapital", 7301),
        (2610, "Utgående moms 25 %", 7369),
        (3001, "Försäljning inom Sverige 25 % moms", 7410),
        (6570, "Bankkostnader", 7513),
    ];
    rows.iter()
        .map(|(n, name, sru)| {
            Account::new(acc(*n), name)
                .expect("account")
                .with_sru_code(Some(SruCode::new(*sru).expect("sru")))
        })
        .collect()
}

pub(super) struct Spec<'a> {
    pub series: &'a str,
    pub seq: u32,
    pub date: NaiveDate,
    pub registered: NaiveDate,
    pub description: &'a str,
    pub lines: Vec<VoucherLine>,
}

pub(super) fn post(ex: &WorkedExample, fy: &FiscalYear, spec: Spec<'_>) -> PostedVoucher {
    let at = spec.registered.and_hms_opt(9, 0, 0).expect("time");
    let clock = FixedClock::new(Utc.from_utc_datetime(&at));
    let series = SeriesCode::new(spec.series).expect("series");
    let mut draft = DraftVoucher::new(
        VoucherId::from(Uuid::from_u128(u128::from(spec.seq) + 100)),
        series.clone(),
        spec.date,
        spec.description,
        &clock,
    );
    draft.lines = spec.lines;
    let check = PostingCheck {
        accounts: &ex.chart,
        years: &ex.years,
        settings: &ex.settings,
        storno_original: None,
    };
    let number = VoucherNumber {
        series,
        year: fy.id(),
        seq: spec.seq,
    };
    draft.post(number, &check, &clock, "max").expect("post")
}

fn spec<'a>(seq: u32, date: NaiveDate, description: &'a str, lines: Vec<VoucherLine>) -> Spec<'a> {
    let registered = date.succ_opt().expect("next day");
    Spec {
        series: "A",
        seq,
        date,
        registered,
        description,
        lines,
    }
}

fn worked_specs() -> Vec<Spec<'static>> {
    let sale = VoucherLine::credit(acc(3001), kr("10000"))
        .with_description("Konsulttjänst mars")
        .with_vat_code(VatCode::Out25);
    vec![
        spec(
            1,
            d(2026, 1, 10),
            "Aktiekapital inbetalt",
            vec![
                VoucherLine::debit(acc(1930), kr("25000")),
                VoucherLine::credit(acc(2081), kr("25000")),
            ],
        ),
        spec(
            2,
            d(2026, 2, 1),
            "Bankavgift",
            vec![
                VoucherLine::debit(acc(6570), kr("100")),
                VoucherLine::credit(acc(1930), kr("100")),
            ],
        ),
        spec(
            3,
            d(2026, 3, 15),
            "Konsultarvode \"Faktura 1\"",
            vec![
                VoucherLine::debit(acc(1510), kr("12500")),
                sale,
                VoucherLine::credit(acc(2610), kr("2500")),
            ],
        ),
        spec(
            4,
            d(2026, 4, 15),
            "Inbetalning kund",
            vec![
                VoucherLine::debit(acc(1930), kr("12500")),
                VoucherLine::credit(acc(1510), kr("12500")),
            ],
        ),
    ]
}

pub(super) fn worked_example() -> WorkedExample {
    let fy = year(2026, d(2026, 1, 1), d(2026, 12, 31));
    let mut ex = WorkedExample {
        settings: settings(),
        chart: chart(),
        years: vec![fy.clone()],
        posted: Vec::new(),
    };
    for s in worked_specs() {
        let v = post(&ex, &fy, s);
        ex.posted.push(v);
    }
    ex
}

pub(super) fn worked_example_doc() -> Sie4Document {
    let ex = worked_example();
    let year = ex.years[0].id();
    build_sie4(
        &ex.settings,
        &ex.chart,
        &ex.years,
        &ex.posted,
        year,
        &gen_info(),
    )
    .expect("build")
}

pub(super) const FIXTURE: &[u8] = include_bytes!("../../tests/fixtures/minimal.se");

fn first_difference(actual: &[u8], expected: &[u8]) -> Option<usize> {
    let shared = actual.len().min(expected.len());
    (0..shared)
        .find(|i| actual[*i] != expected[*i])
        .or((actual.len() != expected.len()).then_some(shared))
}

#[test]
fn test_worked_example_writes_golden_bytes() {
    let actual = write_sie4(&worked_example_doc());
    if let Some(at) = first_difference(&actual, FIXTURE) {
        panic!(
            "first difference at byte {at}\n--- actual ---\n{}\n--- expected ---\n{}",
            from_cp437(&actual),
            from_cp437(FIXTURE)
        );
    }
}

#[test]
fn test_worked_example_fixture_is_cp437_length() {
    assert_eq!(FIXTURE.len(), 1015);
}
