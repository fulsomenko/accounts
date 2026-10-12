use accounting_domain::chart::Account;
use accounting_domain::moms::VatCode;
use accounting_domain::period::{FiscalYear, FiscalYearStatus};
use accounting_domain::reports::{DateRange, LedgerView};
use accounting_domain::voucher::{PostedVoucher, PostedVoucherRecord, VoucherLine, VoucherNumber};
use accounting_domain::{AccountNumber, Amount, FiscalYearId, SeriesCode, VoucherId};
use chrono::{DateTime, NaiveDate};
use uuid::Uuid;

pub(super) struct Ledger {
    pub vouchers: Vec<PostedVoucher>,
    pub accounts: Vec<Account>,
    pub years: Vec<FiscalYear>,
}

impl Ledger {
    pub fn view(&self) -> LedgerView<'_> {
        LedgerView::new(&self.vouchers, &self.accounts, &self.years)
    }

    pub fn range(&self) -> DateRange {
        DateRange::of_year(&self.years[0])
    }
}

pub(super) fn day(month: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2024, month, d).unwrap()
}

fn acc(number: u16) -> AccountNumber {
    AccountNumber::new(number).unwrap()
}

fn debit(number: u16, ore: i64) -> VoucherLine {
    VoucherLine::debit(acc(number), Amount::from_ore(ore))
}

fn credit(number: u16, ore: i64) -> VoucherLine {
    VoucherLine::credit(acc(number), Amount::from_ore(ore))
}

fn voucher(seq: u32, date: NaiveDate, lines: Vec<VoucherLine>) -> PostedVoucher {
    PostedVoucher::try_from(PostedVoucherRecord {
        id: VoucherId::from(Uuid::from_u128(u128::from(seq))),
        number: VoucherNumber {
            series: SeriesCode::new("A").unwrap(),
            year: FiscalYearId::from(Uuid::from_u128(9)),
            seq,
        },
        date,
        registered_at: DateTime::from_timestamp(1_700_000_000 + i64::from(seq), 0).unwrap(),
        description: format!("Verifikation {seq}"),
        lines,
        underlag: Vec::new(),
        storno_of: None,
        stornoed_by: None,
        posted_by: "max".to_string(),
    })
    .unwrap()
}

pub(super) fn ledger() -> Ledger {
    let names = [
        (1930, "Bank"),
        (2081, "Aktiekapital"),
        (2611, "Utgaende moms 25%"),
        (3010, "Forsaljning"),
    ];
    let accounts = names
        .iter()
        .map(|(n, name)| Account::new(acc(*n), name).unwrap())
        .collect();
    let year = FiscalYear::restore(
        FiscalYearId::from(Uuid::from_u128(9)),
        day(1, 1),
        day(12, 31),
        FiscalYearStatus::Open,
    );
    let sale = credit(3010, 100_000).with_vat_code(VatCode::Out25);
    Ledger {
        vouchers: vec![
            voucher(
                1,
                day(1, 15),
                vec![debit(1930, 100_000), credit(2081, 100_000)],
            ),
            voucher(
                2,
                day(2, 10),
                vec![debit(1930, 125_000), sale, credit(2611, 25_000)],
            ),
        ],
        accounts,
        years: vec![year],
    }
}
