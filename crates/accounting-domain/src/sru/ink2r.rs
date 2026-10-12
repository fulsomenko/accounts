use super::ranges::{RangeKind, RangeTable};
use super::table::{FieldRule, FieldSign, FieldSpec, FieldTable};
use super::values::{amount_value, date_rule, round_kronor, FieldValue, FieldValues};
use super::SruError;
use crate::account_number::AccountNumber;
use crate::money::Amount;
use crate::period::FiscalYear;
use std::collections::BTreeMap;

type Sums = BTreeMap<u16, Amount>;

/// INK2R values for `year`. Balance-sheet accounts come from `balances_at_year_end`
/// (cumulative), result accounts from `result_movement` (the year only).
pub fn ink2r_values(
    table: &FieldTable,
    ranges: &RangeTable,
    balances_at_year_end: &BTreeMap<AccountNumber, Amount>,
    result_movement: &BTreeMap<AccountNumber, Amount>,
    year: &FiscalYear,
) -> Result<FieldValues, SruError> {
    let both = balances_at_year_end.iter().chain(result_movement);
    let sums = aggregate_sru(table, ranges, both)?;
    let result = arets_resultat(result_movement);
    let mut out = Vec::new();
    for spec in &table.fields {
        let value = field_value(spec, &sums, result, year)?;
        out.extend(value.map(|v| (spec.code, v)));
    }
    Ok(FieldValues(out))
}

fn aggregate_sru<'a>(
    table: &FieldTable,
    ranges: &RangeTable,
    balances: impl Iterator<Item = (&'a AccountNumber, &'a Amount)>,
) -> Result<Sums, SruError> {
    let mut sums = Sums::new();
    for (&account, &balance) in balances {
        match ranges.kind_of(account) {
            Some(RangeKind::Closing) => {}
            Some(RangeKind::Field(code)) => {
                check_known(table, account, code.get())?;
                *sums.entry(code.get()).or_default() += balance;
            }
            _ if balance.is_zero() => {}
            _ => return Err(SruError::MissingSruCode { account }),
        }
    }
    Ok(sums)
}

fn check_known(table: &FieldTable, account: AccountNumber, code: u16) -> Result<(), SruError> {
    let known = table
        .get(code)
        .is_some_and(|f| matches!(f.rule, FieldRule::Sru | FieldRule::Net { .. }));
    if known {
        return Ok(());
    }
    Err(SruError::UnknownSruCode {
        account,
        code,
        blankett: "INK2R",
    })
}

/// Credit-positive result of the year: accounts 3000..=8989.
fn arets_resultat(result_movement: &BTreeMap<AccountNumber, Amount>) -> Amount {
    -result_movement
        .iter()
        .filter(|(n, _)| (3000..=8989).contains(&n.get()))
        .map(|(_, b)| *b)
        .sum::<Amount>()
}

fn field_value(
    spec: &FieldSpec,
    sums: &Sums,
    result: Amount,
    year: &FiscalYear,
) -> Result<Option<FieldValue>, SruError> {
    let amount = match &spec.rule {
        FieldRule::Sru => signed(spec, sums.get(&spec.code).copied().unwrap_or_default()),
        FieldRule::Net { plus, minus } => net_amount(spec.code, *plus, *minus, sums),
        FieldRule::Rule(name) if name.starts_with("arets_resultat") => result_amount(name, result),
        FieldRule::Rule(name) => return Ok(date_rule(name, year)),
        FieldRule::Input | FieldRule::Flag(_) => return Ok(None),
    };
    amount_value(spec, round_kronor(spec.code, amount)?)
}

fn signed(spec: &FieldSpec, balance: Amount) -> Amount {
    match spec.sign {
        FieldSign::Plus => -balance,
        FieldSign::Star if (7300..=7399).contains(&spec.code) => -balance,
        _ => balance,
    }
}

fn net_amount(code: u16, plus: u16, minus: u16, sums: &Sums) -> Amount {
    let at = |c: u16| sums.get(&c).copied().unwrap_or_default();
    let credit_net = -(at(plus) + at(minus));
    if code == plus && credit_net.is_positive() {
        credit_net
    } else if code == minus && credit_net.is_negative() {
        -credit_net
    } else {
        Amount::ZERO
    }
}

fn result_amount(rule: &str, result: Amount) -> Amount {
    match rule {
        "arets_resultat_vinst" if result.is_positive() => result,
        "arets_resultat_forlust" if result.is_negative() => -result,
        _ => Amount::ZERO,
    }
}
