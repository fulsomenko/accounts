use accounting_domain::chart::Account;
use accounting_domain::moms::VatCode;
use accounting_domain::period::{FiscalYear, FiscalYearStatus};
use accounting_domain::reports::{DateRange, LedgerView};
use accounting_domain::settings::{CompanySettings, VatPeriod};
use accounting_domain::voucher::{
    DraftVoucher, PostedVoucher, PostingCheck, VoucherLine, VoucherNumber,
};
use accounting_domain::{
    AccountNumber, Amount, FiscalYearId, FixedClock, OrgNumber, SequentialIdGen, SeriesCode,
    VoucherId,
};
use chrono::{NaiveDate, TimeZone, Utc};
use uuid::Uuid;

pub(crate) fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("fixture date")
}

pub(crate) fn acc(n: u16) -> AccountNumber {
    AccountNumber::new(n).expect("fixture account")
}

pub(crate) fn kr(s: &str) -> Amount {
    s.parse().expect("fixture amount")
}

pub(crate) fn chart() -> Vec<Account> {
    let rows: [(u16, &str); 8] = [
        (1510, "Kundfordringar"),
        (1930, "Företagskonto"),
        (2081, "Aktiekapital"),
        (2640, "Ingående moms"),
        (3001, "Försäljning inom Sverige 25 % moms"),
        (6540, "IT-tjänster"),
        (6570, "Bankkostnader"),
        (2611, "Utgående moms på försäljning 25 %"),
    ];
    rows.iter()
        .map(|(n, name)| Account::new(acc(*n), name).expect("fixture account"))
        .collect()
}

fn year(seed: u128, start: NaiveDate, end: NaiveDate, status: FiscalYearStatus) -> FiscalYear {
    let id = FiscalYearId::from(Uuid::from_u128(seed));
    FiscalYear::restore(id, start, end, status)
}

pub(crate) fn year_2025() -> FiscalYear {
    year(
        2025,
        d(2025, 1, 1),
        d(2025, 12, 31),
        FiscalYearStatus::Closed,
    )
}

pub(crate) fn year_2026() -> FiscalYear {
    year(2026, d(2026, 1, 1), d(2026, 12, 31), FiscalYearStatus::Open)
}

pub(crate) fn years() -> Vec<FiscalYear> {
    vec![year_2025(), year_2026()]
}

pub(crate) fn settings() -> CompanySettings {
    let org = OrgNumber::parse("556677-8899").expect("fixture org");
    let mut settings = CompanySettings::new(
        "Exempel AB",
        org,
        Some(VatPeriod::Quarterly),
        SeriesCode::default(),
    )
    .expect("fixture settings");
    settings
        .lock_through(d(2025, 12, 31))
        .expect("fixture lock");
    settings
}

pub(crate) struct Ledger {
    pub accounts: Vec<Account>,
    pub years: Vec<FiscalYear>,
    pub settings: CompanySettings,
    pub vouchers: Vec<PostedVoucher>,
    ids: SequentialIdGen,
    clock: FixedClock,
}

impl Ledger {
    pub fn new(accounts: Vec<Account>) -> Self {
        let at = Utc.with_ymd_and_hms(2026, 10, 12, 9, 0, 0).unwrap();
        Self {
            accounts,
            years: years(),
            settings: settings(),
            vouchers: Vec::new(),
            ids: SequentialIdGen::new(),
            clock: FixedClock::new(at),
        }
    }

    pub fn post(&mut self, date: NaiveDate, text: &str, lines: Vec<VoucherLine>) {
        let id = VoucherId::generate(&self.ids);
        let mut draft = DraftVoucher::new(id, SeriesCode::default(), date, text, &self.clock);
        draft.lines = lines;
        let check = PostingCheck {
            accounts: &self.accounts,
            years: &self.years,
            settings: &self.settings,
            storno_original: None,
        };
        let year = draft.validate(&check).expect("fixture voucher is valid");
        let number = VoucherNumber {
            series: SeriesCode::default(),
            year,
            seq: self.vouchers.len() as u32 + 1,
        };
        let posted = draft
            .post(number, &check, &self.clock, "test")
            .expect("fixture voucher posts");
        self.vouchers.push(posted);
    }

    pub fn view(&self) -> LedgerView<'_> {
        LedgerView::new(&self.vouchers, &self.accounts, &self.years)
    }
}

fn dr(n: u16, amount: &str) -> VoucherLine {
    VoucherLine::debit(acc(n), kr(amount))
}

fn cr(n: u16, amount: &str) -> VoucherLine {
    VoucherLine::credit(acc(n), kr(amount))
}

pub(crate) fn ledger() -> Ledger {
    let mut ledger = Ledger::new(chart());
    ledger.post(
        d(2026, 1, 10),
        "Aktiekapital inbetalt",
        vec![dr(1930, "25000"), cr(2081, "25000")],
    );
    ledger.post(
        d(2026, 2, 1),
        "Bankavgift",
        vec![dr(6570, "100"), cr(1930, "100")],
    );
    ledger.post(
        d(2026, 2, 15),
        "Inköp IT-tjänst",
        vec![dr(6540, "800"), dr(2640, "200"), cr(1930, "1000")],
    );
    ledger
}

pub(crate) fn unmapped_vat_ledger() -> Ledger {
    let accounts = chart()
        .into_iter()
        .map(|a| {
            if a.number == acc(2611) {
                a.with_vat_box(None)
            } else {
                a
            }
        })
        .collect();
    let mut ledger = Ledger::new(accounts);
    ledger.post(
        d(2026, 2, 15),
        "Försäljning",
        vec![
            dr(1510, "125"),
            cr(3001, "100").with_vat_code(VatCode::Out25),
            cr(2611, "25"),
        ],
    );
    ledger
}

pub(crate) fn full_year() -> DateRange {
    DateRange::of_year(&year_2026())
}
