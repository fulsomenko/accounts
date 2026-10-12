use super::br_line::{BrGroup, BrLine};
use super::br_map::br_line_for;
use super::mapping::{is_closing_account, rr_line_for, RrLine};
use super::AmountMap;
use crate::account_number::AccountNumber;
use crate::money::Amount;
use accounting_core::{AccountingError, AccountingResult};
use chrono::NaiveDate;
use std::collections::BTreeMap;

pub type RrSums = BTreeMap<RrLine, Amount>;
pub type BrSums = BTreeMap<BrLine, Amount>;

/// One year's balance-sheet inputs.
#[derive(Debug, Clone, Copy)]
pub struct BrInput<'a> {
    pub balances: &'a AmountMap,
    pub prior_2097: Amount,
    pub arets_resultat: Amount,
    pub year_start: NaiveDate,
}

/// Posts BFNAR 2025:2 added; a year starting earlier has no place to show them.
const ADDED_BY_2025_2: [BrLine; 3] = [
    BrLine::ImmOvriga,
    BrLine::BundenOverkursfond,
    BrLine::VarHandelsvaror,
];

fn invalid(message: String) -> AccountingError {
    AccountingError::InvalidInput { message }
}

fn unmapped(account: AccountNumber) -> AccountingError {
    invalid(format!(
        "account {account} has a balance but no place in the K2 uppställningsform"
    ))
}

/// Result-statement values with costs negative (BFNAR 4.3).
pub fn rr_sums(movement: &AmountMap) -> AccountingResult<RrSums> {
    let mut sums = RrSums::new();
    for (&account, &net) in movement {
        if is_closing_account(account) {
            continue;
        }
        let line = rr_line_for(account).ok_or_else(|| unmapped(account))?;
        *sums.entry(line).or_default() -= net;
    }
    Ok(sums)
}

/// Balance-sheet values before the equity rule: assets as stored, everything else credit-normal.
pub fn br_sums(balances: &AmountMap, year_start: NaiveDate) -> AccountingResult<BrSums> {
    let mut sums = BrSums::new();
    for (&account, &net) in balances {
        let line = br_line_for(account).ok_or_else(|| unmapped(account))?;
        let presented = if line.group().is_asset() { net } else { -net };
        *sums.entry(line).or_default() += presented;
    }
    check_edition(&sums, year_start)?;
    Ok(sums)
}

fn check_edition(sums: &BrSums, year_start: NaiveDate) -> AccountingResult<()> {
    let first_edition = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap_or(year_start);
    if year_start >= first_edition {
        return Ok(());
    }
    for line in ADDED_BY_2025_2 {
        if sums.get(&line).is_some_and(|v| !v.is_zero()) {
            return Err(invalid(format!(
                "post '{}' exists only for fiscal years starting 2026-01-01 or later (BFNAR 2025:2)",
                line.label()
            )));
        }
    }
    Ok(())
}

pub fn group_total(sums: &BrSums, keep: impl Fn(BrGroup) -> bool) -> Amount {
    sums.iter()
        .filter(|(line, _)| keep(line.group()))
        .map(|(_, v)| *v)
        .sum()
}

/// Rörelseresultat plus finansiella poster, in RR line order.
pub fn resultat_efter_finansiella(sums: &RrSums) -> Amount {
    sums.range(..=RrLine::Rantekostnader).map(|(_, v)| *v).sum()
}
