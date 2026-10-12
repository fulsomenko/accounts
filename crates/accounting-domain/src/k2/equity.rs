use super::br_line::BrLine;
use super::model::{EgetKapitalRorelse, Resultatdisposition};
use super::sums::{br_sums, BrInput, BrSums};
use crate::account_number::AccountNumber;
use crate::money::Amount;
use accounting_core::AccountingResult;

const EQUITY_LINES: [BrLine; 8] = [
    BrLine::Aktiekapital,
    BrLine::EjRegistreratAktiekapital,
    BrLine::BundenOverkursfond,
    BrLine::Uppskrivningsfond,
    BrLine::Reservfond,
    BrLine::FriOverkursfond,
    BrLine::BalanseratResultat,
    BrLine::AretsResultat,
];

fn get(sums: &BrSums, line: BrLine) -> Amount {
    sums.get(&line).copied().unwrap_or(Amount::ZERO)
}

/// Balance-sheet sums with the free-equity posts derived: Årets resultat from the result statement,
/// Fri överkursfond as the year's movement on 2097, Balanserat resultat as the remainder.
pub fn br_equity_sums(input: &BrInput<'_>) -> AccountingResult<BrSums> {
    let mut sums = br_sums(input.balances, input.year_start)?;
    let b2097 = AccountNumber::new(2097)?;
    let free_others: Amount = input
        .balances
        .iter()
        .filter(|(n, _)| (2090..=2099).contains(&n.get()) && **n != b2097)
        .map(|(_, v)| *v)
        .sum();
    let at_2097 = input.balances.get(&b2097).copied().unwrap_or(Amount::ZERO);
    let arets = input.arets_resultat;
    sums.insert(BrLine::FriOverkursfond, -(at_2097 - input.prior_2097));
    sums.insert(
        BrLine::BalanseratResultat,
        -(free_others + input.prior_2097) - arets,
    );
    sums.insert(BrLine::AretsResultat, arets);
    Ok(sums)
}

fn columns(label: &'static str, sums: &BrSums) -> EgetKapitalRorelse {
    EgetKapitalRorelse::from_columns(label, EQUITY_LINES.map(|line| get(sums, line)))
}

fn only(label: &'static str, slot: usize, value: Amount) -> EgetKapitalRorelse {
    let mut c = [Amount::ZERO; 8];
    c[slot] = value;
    EgetKapitalRorelse::from_columns(label, c)
}

fn combine(rows: &[&EgetKapitalRorelse]) -> [Amount; 8] {
    let mut total = [Amount::ZERO; 8];
    for row in rows {
        for (t, v) in total.iter_mut().zip(row.columns()) {
            *t += v;
        }
    }
    total
}

fn is_blank(row: &EgetKapitalRorelse) -> bool {
    row.columns().iter().all(Amount::is_zero)
}

/// Ingång, disposition, årets resultat, övriga förändringar and utgång; blank optional rows dropped.
pub fn eget_kapital_rows(cur: &BrSums, prev: Option<&BrSums>) -> Vec<EgetKapitalRorelse> {
    let zero = columns("", &BrSums::new());
    let ingang = prev.map_or(zero.clone(), |p| columns("Belopp vid årets ingång", p));
    let prev_result = ingang.arets_resultat;
    let mut disposition = only("Disposition av föregående års resultat", 7, -prev_result);
    disposition.balanserat = prev_result;
    let arets = only("Årets resultat", 7, get(cur, BrLine::AretsResultat));
    let utgang = columns("Belopp vid årets utgång", cur);
    let known = combine(&[&ingang, &disposition, &arets]);
    let other = std::array::from_fn(|i| utgang.columns()[i] - known[i]);
    let ovriga = EgetKapitalRorelse::from_columns("Övriga förändringar", other);
    let optional = [ingang, disposition].into_iter().filter(|r| !is_blank(r));
    let trailing = [ovriga].into_iter().filter(|r| !is_blank(r));
    optional
        .chain([arets])
        .chain(trailing)
        .chain([utgang])
        .collect()
}

pub fn resultatdisposition(cur: &BrSums, utdelning: Amount) -> Resultatdisposition {
    let balanserat = get(cur, BrLine::BalanseratResultat);
    let fri = get(cur, BrLine::FriOverkursfond);
    let arets = get(cur, BrLine::AretsResultat);
    Resultatdisposition {
        balanserat,
        fri_overkursfond: fri,
        arets_resultat: arets,
        utdelning,
        i_ny_rakning: balanserat + fri + arets - utdelning,
    }
}
