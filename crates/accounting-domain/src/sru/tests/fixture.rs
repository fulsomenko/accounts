use crate::account_number::AccountNumber;
use crate::ids::FiscalYearId;
use crate::money::Amount;
use crate::period::FiscalYear;
use crate::sru::{
    ink2_values, ink2r_values, ink2s_values, FieldTable, FieldValues, Ink2sAdjustments,
    Ink2sAnswers, RangeTable,
};
use chrono::NaiveDate;
use std::collections::BTreeMap;

pub fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("date")
}

pub fn n(v: u16) -> AccountNumber {
    AccountNumber::new(v).expect("account number")
}

pub fn kr(v: i64) -> Amount {
    Amount::from_ore(v * 100)
}

pub fn year_2025() -> FiscalYear {
    let id = FiscalYearId::from(uuid::Uuid::from_u128(1));
    FiscalYear::create(id, d(2025, 1, 1), d(2025, 12, 31), &[]).expect("year")
}

pub fn map(entries: &[(u16, Amount)]) -> BTreeMap<AccountNumber, Amount> {
    entries.iter().map(|(a, v)| (n(*a), *v)).collect()
}

pub fn worked_balances() -> BTreeMap<AccountNumber, Amount> {
    map(&[
        (1930, kr(36_300)),
        (2081, kr(-25_000)),
        (2099, kr(-6_987)),
        (2510, kr(-1_813)),
        (2611, kr(-2_500)),
    ])
}

pub fn worked_result() -> BTreeMap<AccountNumber, Amount> {
    map(&[
        (3001, kr(-10_000)),
        (6570, kr(1_200)),
        (8910, kr(1_813)),
        (8999, kr(6_987)),
    ])
}

pub fn ink2r_of(
    balances: &BTreeMap<AccountNumber, Amount>,
    result: &BTreeMap<AccountNumber, Amount>,
) -> Result<FieldValues, crate::sru::SruError> {
    let table = FieldTable::ink2r().expect("table");
    let ranges = RangeTable::ink2().expect("ranges");
    ink2r_values(&table, &ranges, balances, result, &year_2025())
}

pub fn worked_ink2r() -> FieldValues {
    ink2r_of(&worked_balances(), &worked_result()).expect("ink2r")
}

pub const NO_ANSWERS: Ink2sAnswers = Ink2sAnswers {
    uppdragstagare_bitratt: false,
    reviderad: false,
};

pub fn ink2s_of(
    ink2r: &FieldValues,
    adjustments: &Ink2sAdjustments,
) -> Result<FieldValues, crate::sru::SruError> {
    let table = FieldTable::ink2s().expect("table");
    ink2s_values(&table, ink2r, NO_ANSWERS, adjustments, &year_2025())
}

pub fn worked_ink2s() -> FieldValues {
    ink2s_of(&worked_ink2r(), &Ink2sAdjustments::default()).expect("ink2s")
}

pub fn worked_ink2() -> FieldValues {
    ink2_values(&worked_ink2s(), &year_2025())
}
