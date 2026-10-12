use super::br_line::BrGroup;
use super::build::{preceding, year_data};
use super::equity::br_equity_sums;
use super::mapping::RrLine;
use super::model::{FlerarsRad, YearData};
use super::sums::{group_total, resultat_efter_finansiella, rr_sums, BrInput};
use crate::ids::FiscalYearId;
use crate::money::Amount;
use crate::period::FiscalYear;
use crate::voucher::PostedVoucher;
use accounting_core::{AccountingError, AccountingResult};
use chrono::NaiveDate;
use rust_decimal::{Decimal, RoundingStrategy};

const PREVIOUS_YEARS: usize = 3;

/// Justerat eget kapital in percent of balansomslutning; 20.6 % tax is deducted from obeskattade reserver.
pub fn soliditet(
    eget_kapital: Amount,
    obeskattade_reserver: Amount,
    balansomslutning: Amount,
) -> Option<Decimal> {
    if balansomslutning.is_zero() {
        return None;
    }
    let untaxed_equity = obeskattade_reserver.as_decimal() * Decimal::new(794, 3);
    let adjusted = eget_kapital.as_decimal() + untaxed_equity;
    let percent = adjusted / balansomslutning.as_decimal() * Decimal::ONE_HUNDRED;
    Some(percent.round_dp_with_strategy(1, RoundingStrategy::MidpointAwayFromZero))
}

fn flerars_row(data: &YearData) -> AccountingResult<FlerarsRad> {
    let rr = rr_sums(&data.movement)?;
    let arets: Amount = rr.values().copied().sum();
    let br = br_equity_sums(&BrInput {
        balances: &data.balances,
        prior_2097: data.prior_2097,
        arets_resultat: arets,
        year_start: data.year.start(),
    })?;
    let ek = group_total(&br, |g| {
        matches!(g, BrGroup::BundetEgetKapital | BrGroup::FrittEgetKapital)
    });
    let reserver = group_total(&br, |g| g == BrGroup::ObeskattadeReserver);
    let omslutning = group_total(&br, BrGroup::is_asset);
    Ok(FlerarsRad {
        year_end: data.year.end(),
        nettoomsattning: rr
            .get(&RrLine::Nettoomsattning)
            .copied()
            .unwrap_or(Amount::ZERO),
        resultat_efter_finansiella_poster: resultat_efter_finansiella(&rr),
        soliditet_procent: soliditet(ek, reserver, omslutning),
    })
}

/// The year plus up to three earlier closed years, newest first.
pub fn flerarsoversikt(
    years: &[FiscalYear],
    year: FiscalYearId,
    vouchers: &[PostedVoucher],
) -> AccountingResult<Vec<FlerarsRad>> {
    let current =
        years
            .iter()
            .find(|y| y.id() == year)
            .ok_or_else(|| AccountingError::InvalidInput {
                message: format!("fiscal year {year} not found"),
            })?;
    let mut selected = vec![current];
    let mut cursor = current;
    while selected.len() <= PREVIOUS_YEARS {
        match preceding(years, cursor).filter(|y| !y.is_open()) {
            Some(earlier) => {
                selected.push(earlier);
                cursor = earlier;
            }
            None => break,
        }
    }
    selected
        .into_iter()
        .map(|y| flerars_row(&year_data(years, y, vouchers)?))
        .collect()
}

/// Adjacent year pairs (newer, older) whose nettoomsättning differs by more than 30 %.
pub fn nettoomsattning_varierar(rows: &[FlerarsRad]) -> Vec<(NaiveDate, NaiveDate)> {
    let limit = Decimal::new(3, 1);
    rows.windows(2)
        .filter(|w| {
            let change = (w[0].nettoomsattning - w[1].nettoomsattning).abs();
            change.as_decimal() > w[1].nettoomsattning.abs().as_decimal() * limit
        })
        .map(|w| (w[0].year_end, w[1].year_end))
        .collect()
}
