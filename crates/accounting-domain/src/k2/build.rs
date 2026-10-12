use super::equity::{br_equity_sums, eget_kapital_rows, resultatdisposition};
use super::flerars::flerarsoversikt;
use super::model::{K2Document, K2Input, Statement, YearData};
use super::statement::{balansrakning_k2, resultatrakning_k2};
use super::sums::{BrInput, BrSums};
use crate::account_number::AccountNumber;
use crate::ids::FiscalYearId;
use crate::money::Amount;
use crate::org_number::OrgNumber;
use crate::period::FiscalYear;
use crate::reports::LedgerView;
use crate::voucher::PostedVoucher;
use accounting_core::{AccountingError, AccountingResult};

fn invalid(message: String) -> AccountingError {
    AccountingError::InvalidInput { message }
}

/// The year ending last before `year` starts.
pub(super) fn preceding<'a>(years: &'a [FiscalYear], year: &FiscalYear) -> Option<&'a FiscalYear> {
    years
        .iter()
        .filter(|y| y.end() < year.start())
        .max_by_key(|y| y.end())
}

pub(super) fn year_data(
    years: &[FiscalYear],
    year: &FiscalYear,
    vouchers: &[PostedVoucher],
) -> AccountingResult<YearData> {
    let view = LedgerView::new(vouchers, &[], years);
    let all = view.account_balances(year.end())?;
    let (balances, movement) = all
        .iter()
        .partition(|(number, _)| number.class().is_balance_account());
    let prior_2097 = match preceding(years, year) {
        Some(earlier) => view
            .account_balances(earlier.end())?
            .get(AccountNumber::new(2097)?),
        None => Amount::ZERO,
    };
    Ok(YearData {
        year: year.clone(),
        balances,
        movement,
        prior_2097,
    })
}

fn br_input(data: &YearData, arets_resultat: Amount) -> BrInput<'_> {
    BrInput {
        balances: &data.balances,
        prior_2097: data.prior_2097,
        arets_resultat,
        year_start: data.year.start(),
    }
}

fn closed_year(years: &[FiscalYear], year: FiscalYearId) -> AccountingResult<&FiscalYear> {
    let fy = years
        .iter()
        .find(|y| y.id() == year)
        .ok_or_else(|| invalid(format!("fiscal year {year} not found")))?;
    if fy.is_open() {
        return Err(invalid(
            "årsredovisning requires a closed fiscal year; run `bokslut close` first".into(),
        ));
    }
    Ok(fy)
}

struct Statements {
    resultatrakning: Statement,
    balansrakning: Statement,
    cur_sums: BrSums,
    prev_sums: Option<BrSums>,
}

fn statements(cur: &YearData, prev: Option<&YearData>) -> AccountingResult<Statements> {
    let (resultatrakning, arets) = resultatrakning_k2(&cur.movement, prev.map(|p| &p.movement))?;
    let arets_prev = resultatrakning
        .value_of("Årets resultat")
        .and_then(|c| c.previous);
    let cur_in = br_input(cur, arets);
    let prev_in = prev.zip(arets_prev).map(|(p, a)| br_input(p, a));
    let balansrakning = balansrakning_k2(cur_in, prev_in)?;
    Ok(Statements {
        resultatrakning,
        balansrakning,
        cur_sums: br_equity_sums(&cur_in)?,
        prev_sums: prev_in.as_ref().map(br_equity_sums).transpose()?,
    })
}

/// `vouchers` = every posted voucher (all years). `year` must be Closed.
pub fn build_k2(
    company_name: &str,
    org_number: &OrgNumber,
    years: &[FiscalYear],
    year: FiscalYearId,
    vouchers: &[PostedVoucher],
    input: K2Input,
) -> AccountingResult<K2Document> {
    let fy = closed_year(years, year)?;
    let cur = year_data(years, fy, vouchers)?;
    let prev = preceding(years, fy)
        .map(|p| year_data(years, p, vouchers))
        .transpose()?;
    let st = statements(&cur, prev.as_ref())?;
    Ok(K2Document {
        company_name: company_name.to_string(),
        org_number: org_number.clone(),
        year: fy.clone(),
        previous_year: prev.map(|p| p.year),
        flerarsoversikt: flerarsoversikt(years, year, vouchers)?,
        eget_kapital: eget_kapital_rows(&st.cur_sums, st.prev_sums.as_ref()),
        resultatdisposition: resultatdisposition(&st.cur_sums, input.utdelning),
        resultatrakning: st.resultatrakning,
        balansrakning: st.balansrakning,
        input,
    })
}
