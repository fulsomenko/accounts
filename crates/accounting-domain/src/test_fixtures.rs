use crate::chart::Account;
use crate::period::{FiscalYear, FiscalYearStatus};
use crate::settings::CompanySettings;
use crate::voucher::{
    DraftVoucher, PostedVoucher, PostingCheck, VoucherError, VoucherLine, VoucherNumber,
};
use crate::{
    AccountNumber, Amount, FiscalYearId, FixedClock, OrgNumber, SequentialIdGen, SeriesCode,
    VatCode, VatPeriod, VoucherId,
};
use chrono::{NaiveDate, TimeZone, Utc};
use std::collections::BTreeMap;
use uuid::Uuid;

pub(crate) fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("fixture date")
}

pub(crate) fn kr(s: &str) -> Amount {
    s.parse().expect("fixture amount")
}

pub(crate) fn acc(n: u16) -> AccountNumber {
    AccountNumber::new(n).expect("fixture account number")
}

pub(crate) fn chart() -> Vec<Account> {
    let rows: [(u16, &str); 19] = [
        (1510, "Kundfordringar"),
        (1630, "Skattekonto"),
        (1650, "Momsfordran"),
        (1930, "Företagskonto"),
        (1940, "Övriga bankkonton"),
        (2081, "Aktiekapital"),
        (2099, "Årets resultat"),
        (2510, "Skatteskulder"),
        (2610, "Utgående moms 25 %"),
        (2614, "Utgående moms omvänd skattskyldighet 25 %"),
        (2640, "Ingående moms"),
        (2645, "Beräknad ingående moms på förvärv från utlandet"),
        (2650, "Redovisningskonto för moms"),
        (3001, "Försäljning inom Sverige 25 % moms"),
        (3740, "Öres- och kronutjämning"),
        (6540, "IT-tjänster"),
        (6570, "Bankkostnader"),
        (8910, "Skatt som belastar årets resultat"),
        (8999, "Årets resultat"),
    ];
    rows.iter()
        .map(|(n, name)| {
            let mut a = Account::new(acc(*n), name).expect("fixture account");
            if *n == 1940 {
                a.deactivate();
            }
            a
        })
        .collect()
}

fn year(y: u128, from: NaiveDate, to: NaiveDate) -> FiscalYear {
    FiscalYear::restore(
        FiscalYearId::from(Uuid::from_u128(y)),
        from,
        to,
        FiscalYearStatus::Open,
    )
}

pub(crate) fn fy2025() -> FiscalYear {
    year(2025, d(2025, 1, 1), d(2025, 12, 31))
}

pub(crate) fn fy2026() -> FiscalYear {
    year(2026, d(2026, 1, 1), d(2026, 12, 31))
}

pub(crate) fn closed(y: &FiscalYear) -> FiscalYear {
    FiscalYear::restore(y.id(), y.start(), y.end(), FiscalYearStatus::Closed)
}

pub(crate) fn settings() -> CompanySettings {
    CompanySettings::new(
        "Exempel AB",
        OrgNumber::parse("556677-8899").expect("fixture org"),
        Some(VatPeriod::Quarterly),
        SeriesCode::default(),
    )
    .expect("fixture settings")
}

pub(crate) fn clock() -> FixedClock {
    FixedClock::new(Utc.with_ymd_and_hms(2026, 10, 12, 9, 0, 0).unwrap())
}

/// Mimics an adapter: per-(year, series) gap-free counter, posts through `DraftVoucher::post`.
pub(crate) struct Poster {
    pub accounts: Vec<Account>,
    pub years: Vec<FiscalYear>,
    pub settings: CompanySettings,
    pub clock: FixedClock,
    pub ids: SequentialIdGen,
    next: BTreeMap<(FiscalYearId, SeriesCode), u32>,
    posted: Vec<PostedVoucher>,
}

impl Poster {
    pub(crate) fn new() -> Self {
        Self {
            accounts: chart(),
            years: vec![fy2025(), fy2026()],
            settings: settings(),
            clock: clock(),
            ids: SequentialIdGen::new(),
            next: BTreeMap::new(),
            posted: Vec::new(),
        }
    }

    pub(crate) fn draft(
        &self,
        date: NaiveDate,
        text: &str,
        lines: Vec<VoucherLine>,
    ) -> DraftVoucher {
        let id = VoucherId::generate(&self.ids);
        let mut draft = DraftVoucher::new(id, SeriesCode::default(), date, text, &self.clock);
        draft.lines = lines;
        draft
    }

    pub(crate) fn post(&mut self, draft: DraftVoucher) -> Result<PostedVoucher, VoucherError> {
        let original = draft.storno_of().and_then(|id| self.get(id)).cloned();
        let check = PostingCheck {
            accounts: &self.accounts,
            years: &self.years,
            settings: &self.settings,
            storno_original: original.as_ref(),
        };
        let year = draft.validate(&check)?;
        let key = (year, draft.series.clone());
        let seq = self.next.get(&key).copied().unwrap_or(0) + 1;
        let number = VoucherNumber {
            series: draft.series.clone(),
            year,
            seq,
        };
        let posted = draft.post(number, &check, &self.clock, "max")?;
        self.next.insert(key, seq);
        if let Some(original) = original {
            let updated = original.with_stornoed_by(&posted)?;
            if let Some(slot) = self.posted.iter_mut().find(|p| p.id() == updated.id()) {
                *slot = updated;
            }
        }
        self.posted.push(posted.clone());
        Ok(posted)
    }

    pub(crate) fn post_lines(
        &mut self,
        date: NaiveDate,
        text: &str,
        lines: Vec<VoucherLine>,
    ) -> Result<PostedVoucher, VoucherError> {
        let draft = self.draft(date, text, lines);
        self.post(draft)
    }

    pub(crate) fn posted(&self) -> &[PostedVoucher] {
        &self.posted
    }

    pub(crate) fn get(&self, id: VoucherId) -> Option<&PostedVoucher> {
        self.posted.iter().find(|p| p.id() == id)
    }
}

fn dr(n: u16, amount: &str) -> VoucherLine {
    VoucherLine::debit(acc(n), kr(amount))
}

fn cr(n: u16, amount: &str) -> VoucherLine {
    VoucherLine::credit(acc(n), kr(amount))
}

pub(crate) fn worked_example() -> (Poster, Vec<PostedVoucher>) {
    let mut poster = Poster::new();
    let rows = [
        (
            d(2025, 1, 10),
            "Aktiekapital inbetalt",
            vec![dr(1930, "25000"), cr(2081, "25000")],
        ),
        (
            d(2025, 2, 1),
            "Bankavgift",
            vec![dr(6570, "100"), cr(1930, "100")],
        ),
        (
            d(2025, 3, 15),
            "Konsultarvode",
            vec![
                dr(1510, "12500"),
                cr(3001, "10000").with_vat_code(VatCode::Out25),
                cr(2610, "2500"),
            ],
        ),
        (
            d(2025, 4, 15),
            "Inbetalning kund",
            vec![dr(1930, "12500"), cr(1510, "12500")],
        ),
    ];
    let vouchers = rows
        .into_iter()
        .map(|(date, text, lines)| {
            poster
                .post_lines(date, text, lines)
                .expect("worked example")
        })
        .collect();
    (poster, vouchers)
}
